package handlers

import (
	"net/http"
	"regexp"
	"strings"
	"time"

	"github.com/aavishield/admin-api/internal/models"
	"github.com/gin-gonic/gin"
	"github.com/google/uuid"
	"gorm.io/gorm"
	"gorm.io/gorm/clause"
)

// SSL inspection that learns.
//
// When an app on a device refuses inspection (it pins certificates, keeps
// its own CA list, needs a client certificate, or speaks only HTTP/2), the
// agent stops inspecting that host on that device for a day and reports it
// here. This decides whether the whole platform should be passed through
// for everyone, so no other employee hits the same failure:
//
//   - A platform with a known category (a URL category or a managed
//     application) is passed through for the org as soon as one of its
//     devices reports it.
//   - An uncategorised platform is passed through after two different
//     devices in the org, or two organisations, report it. A single device
//     can never switch inspection off for an unknown domain.

const (
	learnedBypassTTL       = 30 * 24 * time.Hour
	learnedMinDevices      = 2
	maxLearnedPerOrgServed = 500
)

var hostnameRe = regexp.MustCompile(`^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$`)

// registrableDomain is the platform a host belongs to: the last two labels,
// or three under a two-letter country code's second level (co.uk, com.au).
func registrableDomain(host string) string {
	parts := strings.Split(strings.Trim(strings.ToLower(host), "."), ".")
	if len(parts) <= 2 {
		return strings.Join(parts, ".")
	}
	tld, second := parts[len(parts)-1], parts[len(parts)-2]
	if len(tld) == 2 {
		switch second {
		case "co", "com", "net", "org", "gov", "ac", "edu", "ne", "or":
			return strings.Join(parts[len(parts)-3:], ".")
		}
	}
	return strings.Join(parts[len(parts)-2:], ".")
}

// domainSuffixes: "a.b.example.com" → a.b.example.com, b.example.com, example.com.
func domainSuffixes(host string) []string {
	parts := strings.Split(host, ".")
	out := make([]string, 0, len(parts))
	for i := 0; i < len(parts)-1; i++ {
		out = append(out, strings.Join(parts[i:], "."))
	}
	return out
}

// mitmCategorised reports whether a reported host belongs to a known
// platform: one with a URL category or a managed application.
func (h *AgentHandler) mitmCategorised(host, domain string) bool {
	candidates := append(domainSuffixes(host), domain)
	var n int64
	h.db.Model(&models.CategoryDomain{}).
		Joins("JOIN url_categories ON url_categories.id = category_domains.category_id").
		Where("category_domains.domain IN ?", candidates).
		Count(&n)
	if n > 0 {
		return true
	}
	var apps []models.ManagedApplication
	h.db.Select("domains").Find(&apps)
	for _, a := range apps {
		for _, d := range a.Domains {
			d = strings.ToLower(strings.TrimPrefix(d, "*."))
			if d == domain || d == host || strings.HasSuffix(host, "."+d) {
				return true
			}
		}
	}
	return false
}

// ReportMITMRefusal handles POST /internal/agent/mitm-refusal
// {"host": "my.parallels.com", "reason": "refused_certificate"}.
func (h *AgentHandler) ReportMITMRefusal(c *gin.Context) {
	deviceID, orgID, empID := h.authAgent(c)
	if deviceID == uuid.Nil {
		return
	}
	var req struct {
		Host   string `json:"host"`
		Reason string `json:"reason"`
	}
	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}
	host := strings.TrimPrefix(strings.ToLower(strings.TrimSpace(req.Host)), "www.")
	if len(host) > 253 || !hostnameRe.MatchString(host) {
		c.JSON(http.StatusBadRequest, gin.H{"error": "host must be a hostname"})
		return
	}
	reason := req.Reason
	if len(reason) > 40 {
		reason = reason[:40]
	}
	domain := registrableDomain(host)
	categorised := h.mitmCategorised(host, domain)
	wasLearned := h.learnedBypass(orgID, domain)

	now := time.Now()
	row := models.MITMRefusal{
		OrgID: orgID, DeviceID: deviceID, Host: host, Domain: domain, Reason: reason,
		Categorised: categorised, Count: 1, FirstSeen: now, LastSeen: now,
	}
	h.db.Clauses(clause.OnConflict{
		Columns:   []clause.Column{{Name: "org_id"}, {Name: "device_id"}, {Name: "host"}},
		DoUpdates: clause.Assignments(map[string]any{"count": gorm.Expr("mitm_refusals.count + 1"), "last_seen": now, "reason": reason, "categorised": categorised}),
	}).Create(&row)

	learned := h.learnedBypass(orgID, domain)
	if learned && !wasLearned {
		event := &models.ActivityEvent{
			Action: models.EventActionLogged, PolicyName: "SSL inspection bypassed automatically",
			Metadata: map[string]any{"domain": domain, "host": host, "reason": reason, "note": "The platform's apps refuse inspection, so it is passed through for every device."},
		}
		event.OrgID, event.EmployeeID, event.DeviceID = orgID, empID, &deviceID
		event.EventType, event.Target, event.TargetDomain = models.EventTypeWebRequest, host, domain
		event.Category, event.Timestamp = "ssl_inspection", now
		_ = recordAndBroadcast(c.Request.Context(), h.db, h.hub, event)
	}
	c.JSON(http.StatusOK, gin.H{"domain": domain, "bypass_for_everyone": learned})
}

// learnedBypass: whether `domain` is passed through for every device of
// this org.
func (h *AgentHandler) learnedBypass(orgID uuid.UUID, domain string) bool {
	for _, d := range h.learnedBypassDomains(orgID) {
		if d == domain {
			return true
		}
	}
	return false
}

// learnedBypassDomains: platforms passed through for this org. A
// categorised platform needs one report from this org; an
// uncategorised one needs two devices in this org, or two organisations.
func (h *AgentHandler) learnedBypassDomains(orgID uuid.UUID) []string {
	var domains []string
	h.db.Raw(`
		SELECT domain FROM mitm_refusals
		WHERE last_seen > ?
		GROUP BY domain
		HAVING (bool_or(categorised) AND bool_or(org_id = ?))
		    OR COUNT(DISTINCT device_id) FILTER (WHERE org_id = ?) >= ?
		    OR (COUNT(DISTINCT org_id) >= 2 AND bool_or(org_id = ?))
		ORDER BY MAX(last_seen) DESC
		LIMIT ?`,
		time.Now().Add(-learnedBypassTTL), orgID, orgID, learnedMinDevices, orgID, maxLearnedPerOrgServed).Scan(&domains)
	return domains
}
