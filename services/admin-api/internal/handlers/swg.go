package handlers

import (
	"net/http"
	"net/url"
	"strconv"
	"strings"

	"github.com/gin-gonic/gin"
	"github.com/google/uuid"
	"gorm.io/gorm"

	"github.com/aavishield/admin-api/internal/dataplane"
	"github.com/aavishield/admin-api/internal/middleware"
	"github.com/aavishield/admin-api/internal/models"
	"github.com/aavishield/admin-api/internal/riskengine"
	"github.com/aavishield/admin-api/internal/threatintelclient"
)

type SWGHandler struct {
	db *gorm.DB
}

func NewSWGHandler(db *gorm.DB) *SWGHandler {
	return &SWGHandler{db: db}
}

// ThreatLookup handles GET /swg/threat-lookup?domain=|ip=|hash=
// Dashboard-facing reputation check. Proxies to threatintel-service when
// configured (covering domains, IPs, and file hashes); otherwise falls back to
// the in-process riskengine for domains only.
func (h *SWGHandler) ThreatLookup(c *gin.Context) {
	orgID := c.GetString("scoped_org_id")
	if orgID == "" {
		c.JSON(http.StatusForbidden, gin.H{"error": "No organization context"})
		return
	}

	var kind, indicator string
	switch {
	case c.Query("domain") != "":
		kind, indicator = "domain", strings.TrimSpace(c.Query("domain"))
	case c.Query("ip") != "":
		kind, indicator = "ip", strings.TrimSpace(c.Query("ip"))
	case c.Query("hash") != "":
		kind, indicator = "hash", strings.TrimSpace(c.Query("hash"))
	default:
		c.JSON(http.StatusBadRequest, gin.H{"error": "one of domain/ip/hash query params required"})
		return
	}

	if threatintelclient.Enabled() {
		if r, err := threatintelclient.Lookup(c.Request.Context(), orgID, kind, indicator); err == nil {
			c.JSON(http.StatusOK, r)
			return
		}
		// fall through to in-process fallback on error
	}

	if kind != "domain" {
		// The in-process engine only scores domains; IP/hash intel needs the
		// microservice. Report an honest "unknown" rather than a false clean.
		c.JSON(http.StatusOK, gin.H{
			"indicator": indicator, "kind": kind, "score": 0, "band": "allow",
			"threat_intel_hit": false, "category": "unknown",
			"reasons": []string{"IP/hash reputation requires threatintel-service (not configured)"},
		})
		return
	}

	a := riskengine.Assess(h.db, indicator)
	band := "allow"
	if a.Score >= 80 {
		band = "block"
	} else if a.Score >= 50 {
		band = "alert"
	}
	c.JSON(http.StatusOK, gin.H{
		"indicator": a.Domain, "kind": "domain", "score": a.Score, "band": band,
		"category": a.Category, "threat_intel_hit": a.ThreatIntel, "reasons": a.Reasons,
	})
}

// ─── Domain Rules ──────────────────────────────────────────────────────────────

// ListDomainRules handles GET /swg/rules
func (h *SWGHandler) ListDomainRules(c *gin.Context) {
	orgID := c.GetString("scoped_org_id")

	page, _ := strconv.Atoi(c.DefaultQuery("page", "1"))
	limit, _ := strconv.Atoi(c.DefaultQuery("limit", "50"))
	search := c.Query("search")
	action := c.Query("action")
	category := c.Query("category")

	if page < 1 {
		page = 1
	}
	if limit > 200 {
		limit = 200
	}

	q := h.db.Where("org_id = ? OR org_id IS NULL", orgID)
	if search != "" {
		q = q.Where("domain LIKE ?", "%"+search+"%")
	}
	if action != "" {
		q = q.Where("action = ?", action)
	}
	if category != "" {
		q = q.Where("category = ?", category)
	}

	var total int64
	q.Model(&models.DomainRule{}).Count(&total)

	var rules []models.DomainRule
	q.Order("created_at DESC").Offset((page - 1) * limit).Limit(limit).Find(&rules)

	c.JSON(http.StatusOK, gin.H{"data": rules, "total": total, "page": page, "limit": limit})
}

// CreateDomainRule handles POST /swg/rules
func (h *SWGHandler) CreateDomainRule(c *gin.Context) {
	orgID := middleware.GetScopedOrgID(c)
	orgUUID, _ := uuid.Parse(orgID)

	var req struct {
		Domain   string `json:"domain" binding:"required"`
		Action   string `json:"action"`
		RuleType string `json:"rule_type"`
		Category string `json:"category"`
		Reason   string `json:"reason"`
		IsGlobal bool   `json:"is_global"`
	}
	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}

	action := req.Action
	if action == "" {
		action = req.RuleType
	}
	if action == "" {
		action = "block"
	}

	rule := models.DomainRule{
		Domain:   req.Domain,
		Action:   models.PolicyAction(action),
		Category: req.Category,
		Reason:   req.Reason,
		Enabled:  true,
	}
	// is_global (OrgID nil) makes a rule apply to every organization on the
	// platform — only a superadmin may set it. Any other caller's request is
	// honored as an org-scoped rule regardless of what they sent, so this
	// can't be used to plant a rule outside their own org.
	role, _ := c.Get(middleware.ContextKeyRole)
	isSuperAdmin := role == models.RoleSuperAdmin
	if !req.IsGlobal || !isSuperAdmin {
		rule.OrgID = &orgUUID
	}

	if err := h.db.Create(&rule).Error; err != nil {
		c.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to create rule"})
		return
	}
	c.JSON(http.StatusCreated, rule)
}

// DeleteDomainRule handles DELETE /swg/rules/:id
func (h *SWGHandler) DeleteDomainRule(c *gin.Context) {
	orgID := c.GetString("scoped_org_id")
	ruleID := c.Param("id")

	result := h.db.Where("id = ? AND org_id = ?", ruleID, orgID).Delete(&models.DomainRule{})
	if result.RowsAffected == 0 {
		c.JSON(http.StatusNotFound, gin.H{"error": "Rule not found"})
		return
	}
	c.JSON(http.StatusOK, gin.H{"message": "Rule deleted"})
}

// ─── URL Categories ────────────────────────────────────────────────────────────

// ListCategories handles GET /swg/categories — feeds the policy builder's
// category picker, so a category this org deleted (CategoryHandler.Delete)
// must not be offerable as a new policy condition either.
func (h *SWGHandler) ListCategories(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))

	var hiddenIDs []uuid.UUID
	h.db.Model(&models.CategoryExclusion{}).Where("org_id = ?", orgID).Pluck("category_id", &hiddenIDs)

	q := h.db.Order("name ASC")
	if len(hiddenIDs) > 0 {
		q = q.Where("id NOT IN ?", hiddenIDs)
	}
	var categories []models.URLCategory
	q.Find(&categories)
	c.JSON(http.StatusOK, categories)
}

// ─── SWG Stats ─────────────────────────────────────────────────────────────────

// Stats handles GET /swg/stats
func (h *SWGHandler) Stats(c *gin.Context) {
	orgID := c.GetString("scoped_org_id")

	type CategoryStat struct {
		Category string `json:"category"`
		Count    int    `json:"count"`
	}
	st, ok := eventStore(c, orgID)
	if !ok {
		return
	}
	ctx := c.Request.Context()
	blocked := dataplane.EventQuery{OrgID: orgUUID(c), Actions: dataplane.Strings(models.EventActionBlocked)}

	topBlocked := []CategoryStat{}
	if groups, err := st.GroupEvents(ctx, blocked, "category", 11); err == nil {
		for _, g := range groups {
			if g.Key != "" && len(topBlocked) < 10 {
				topBlocked = append(topBlocked, CategoryStat{g.Key, int(g.Count)})
			}
		}
	}

	type domainStat struct {
		Domain string `json:"domain"`
		Count  int    `json:"count"`
	}
	topBlockedDomains := []domainStat{}
	byDomain := blocked
	byDomain.HasTargetDomain = true
	if groups, err := st.GroupEvents(ctx, byDomain, "target_domain", 10); err == nil {
		for _, g := range groups {
			topBlockedDomains = append(topBlockedDomains, domainStat{g.Key, int(g.Count)})
		}
	}

	web := blocked
	web.EventTypes = dataplane.Strings(models.EventTypeWebRequest, models.EventTypeDNSQuery)
	totalBlocked, err := st.CountEvents(ctx, web)
	if err != nil {
		respondStoreError(c, err)
		return
	}

	var ruleCount int64
	h.db.Model(&models.DomainRule{}).Where("org_id = ? OR org_id IS NULL", orgID).Count(&ruleCount)

	c.JSON(http.StatusOK, gin.H{
		"total_blocked": totalBlocked,
		// total_allowed is deliberately gone: "allowed" web requests are
		// routine traffic that is no longer stored at all (see
		// dropAllowedEvents), so a count of them would only ever be a
		// historical figure frozen at whatever it was before that change —
		// never a live number — which is worse than not showing one.
		"top_blocked_categories": topBlocked,
		"top_blocked_domains":    topBlockedDomains,
		"rule_count":             ruleCount,
	})
}

// ─── Policy Check ──────────────────────────────────────────────────────────────

// CheckURLDashboard handles POST /swg/check for the company dashboard.
func (h *SWGHandler) CheckURLDashboard(c *gin.Context) {
	orgID := middleware.GetScopedOrgID(c)

	var req struct {
		URL    string `json:"url" binding:"required"`
		Domain string `json:"domain"`
	}
	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}

	domain := req.Domain
	if domain == "" {
		domain = extractDomainFromURL(req.URL)
	}
	if domain == "" {
		c.JSON(http.StatusBadRequest, gin.H{"error": "Invalid URL or domain"})
		return
	}

	result := h.evaluateURL(orgID, domain, "")
	blocked := result["action"] == "block" || result["action"] == models.PolicyActionBlock
	c.JSON(http.StatusOK, gin.H{
		"blocked":   blocked,
		"action":    result["action"],
		"reason":    result["reason"],
		"category":  result["category"],
		"domain":    domain,
		"rule_id":   result["rule_id"],
		"policy_id": result["policy_id"],
	})
}

func extractDomainFromURL(raw string) string {
	raw = strings.TrimSpace(raw)
	if raw == "" {
		return ""
	}
	if !strings.Contains(raw, "://") {
		raw = "https://" + raw
	}
	u, err := url.Parse(raw)
	if err != nil || u.Host == "" {
		return ""
	}
	host := u.Hostname()
	return strings.TrimPrefix(strings.ToLower(host), "www.")
}

func (h *SWGHandler) evaluateURL(orgID, domain, category string) gin.H {
	// A rule on a domain covers its subdomains, so check the host itself and
	// then each parent domain (cdn.instagram.com -> instagram.com), exactly as
	// the agent's policy cache does (endpoint-agent policy_cache.rs check).
	// Without this walk the tester reported "allow" for any non-www subdomain
	// the agent in fact blocks, so the admin's preview disagreed with real
	// enforcement. Single-label parents are skipped so a rule never matches a
	// whole TLD.
	var policies []models.Policy
	h.db.Where("org_id = ? AND enabled = true", orgID).
		Order("priority ASC").
		Find(&policies)

	for _, cand := range policyDomainCandidates(domain) {
		if res := h.matchDomainRules(orgID, cand, policies); res != nil {
			return res
		}
	}

	return gin.H{"action": "allow", "reason": "no matching rule"}
}

// policyDomainCandidates returns the host and each of its parent domains, most
// specific first, mirroring the agent's PolicyCache::check. Single-label
// parents (a bare TLD) are dropped so a rule can never match a whole TLD.
func policyDomainCandidates(domain string) []string {
	domain = strings.TrimPrefix(strings.ToLower(strings.TrimSpace(domain)), "www.")
	if domain == "" {
		return nil
	}
	cands := []string{domain}
	parts := strings.Split(domain, ".")
	for i := 1; i < len(parts); i++ {
		parent := strings.Join(parts[i:], ".")
		if !strings.Contains(parent, ".") {
			continue // never match a whole TLD
		}
		cands = append(cands, parent)
	}
	return cands
}

// matchDomainRules evaluates one exact domain against the org's domain rules
// and policies, returning nil when nothing matches. The caller walks parent
// domains, so this must not itself do suffix matching.
func (h *SWGHandler) matchDomainRules(orgID, domain string, policies []models.Policy) gin.H {
	var rule models.DomainRule
	err := h.db.Where("(org_id = ? OR org_id IS NULL) AND domain = ? AND enabled = true", orgID, domain).
		Order("org_id DESC NULLS LAST").
		First(&rule).Error
	if err == nil {
		return gin.H{
			"action":   rule.Action,
			"reason":   rule.Reason,
			"category": rule.Category,
			"rule_id":  rule.ID,
		}
	}

	for _, p := range policies {
		// A category policy lists slugs like "dating", not domains. The tester
		// used to compare those slugs against a `category` argument that its
		// only caller passes empty — so a category policy never matched here,
		// and the tester reported "allowed" for a domain the agent was in fact
		// blocking (the agent path expands categories via resolvePolicyDomains).
		// Expand the same way so the tester agrees with real enforcement.
		if hasCat, _ := p.Rules["categories"].([]any); len(hasCat) > 0 {
			for _, d := range ResolvePolicyDomains(h.db, p) {
				if strings.EqualFold(domain, strings.TrimSpace(d)) {
					return gin.H{
						"action":      p.Action,
						"policy_id":   p.ID,
						"policy_name": p.Name,
						"reason":      "Blocked by category policy: " + p.Name,
					}
				}
			}
		}
		// Check explicit URL/domain lists in policy rules
		if urls, ok := p.Rules["urls"].([]any); ok {
			for _, u := range urls {
				if s, ok := u.(string); ok && strings.EqualFold(domain, strings.TrimSpace(s)) {
					return gin.H{
						"action":      p.Action,
						"policy_id":   p.ID,
						"policy_name": p.Name,
						"reason":      "URL blocked by policy: " + p.Name,
					}
				}
			}
		}
		if domains, ok := p.Rules["domains"].([]any); ok {
			for _, d := range domains {
				if s, ok := d.(string); ok && strings.EqualFold(domain, strings.TrimSpace(s)) {
					return gin.H{
						"action":      p.Action,
						"policy_id":   p.ID,
						"policy_name": p.Name,
						"reason":      "Domain blocked by policy: " + p.Name,
					}
				}
			}
		}
	}

	return nil
}
