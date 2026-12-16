package handlers

import (
	"context"
	"errors"
	"net/http"
	"strings"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/google/uuid"
	"gorm.io/gorm"

	"github.com/aavishield/admin-api/internal/dataplane"
	"github.com/aavishield/admin-api/internal/models"
)

// MonitoringIngestHandler receives sessions, screenshots and activity from the
// agent. It shares the agent auth (device_id:agent_key) with the other
// /internal/agent routes.
//
// Sessions and screenshot records go to the org's data store and images to
// its file storage (see internal/dataplane) — Aavishield's own, or the
// company's when it keeps its data itself.
type MonitoringIngestHandler struct {
	db      *gorm.DB
	agentH  *AgentHandler
	maxSize int64
}

func NewMonitoringIngestHandler(db *gorm.DB, agentH *AgentHandler) *MonitoringIngestHandler {
	return &MonitoringIngestHandler{
		db:      db,
		agentH:  agentH,
		maxSize: 8 * 1024 * 1024, // a full-screen webp is well under this
	}
}

// screenshotSettingsFor returns an org's settings, creating defaults on first
// use so the agent always has something to read.
func screenshotSettingsFor(db *gorm.DB, orgID uuid.UUID) models.ScreenshotSettings {
	var s models.ScreenshotSettings
	if err := db.Where("org_id = ?", orgID).First(&s).Error; err == gorm.ErrRecordNotFound {
		s = models.DefaultScreenshotSettings(orgID)
		db.Create(&s)
	}
	// Self-serve trials never capture screens, whatever is saved.
	if s.Enabled && screenshotsLockedForTrial(db, orgID) {
		s.Enabled = false
	}
	return s
}

// StartSession handles POST /internal/agent/session/start.
func (h *MonitoringIngestHandler) StartSession(c *gin.Context) {
	deviceID, orgID, empID := h.agentH.authAgent(c)
	if deviceID == uuid.Nil {
		return
	}

	var in struct {
		Hostname  string `json:"hostname"`
		IP        string `json:"ip"`
		StartedAt string `json:"started_at"`
	}
	_ = c.ShouldBindJSON(&in)

	started := time.Now()
	if in.StartedAt != "" {
		if t, err := time.Parse(time.RFC3339, in.StartedAt); err == nil {
			started = t
		}
	}
	ip := in.IP
	if ip == "" {
		ip = c.ClientIP()
	}

	// An agent restart is not a new work session. This used to create one
	// unconditionally, so every restart — an update, a crash, waking from
	// sleep, or an admin debugging on the device — left the previous
	// session open and started another beside it. Six restarts inside
	// twenty minutes produced six rows all reading "→ live" at once, most
	// of them with no screenshots at all, because each one was abandoned
	// before its first capture interval elapsed.
	//
	// StartStaleSessionSweep does eventually close them, but it is the
	// backstop for an agent that never comes back, not an answer to one
	// that did: it waits out staleAfter before acting, and in the meantime
	// the dashboard shows work fragmented across sessions that were really
	// one stretch at the desk.
	//
	// So a device that already has an open session continues it. The same
	// staleness rule the sweep uses decides "already": a session still
	// being written to is the one this agent was in before it restarted,
	// while one that went quiet long enough for the sweep to be about to
	// close anyway is genuinely over, and the work resuming now deserves a
	// row of its own.
	st, ok := eventStore(c, orgID.String())
	if !ok {
		return
	}
	ctx := c.Request.Context()
	open := true
	existing, err := st.FindSessions(ctx, dataplane.SessionQuery{
		OrgID: orgID, DeviceID: &deviceID, Open: &open,
		UpdatedSince: time.Now().Add(-StaleSessionAfter), OrderBy: "updated_at_desc", Limit: 1,
	})
	if err != nil {
		respondStoreError(c, err)
		return
	}
	if len(existing) > 0 {
		c.JSON(http.StatusOK, gin.H{"session_id": existing[0].ID, "resumed": true})
		return
	}

	session := models.WorkSession{
		OrgID:      orgID,
		EmployeeID: empID,
		DeviceID:   &deviceID,
		StartedAt:  started,
		Hostname:   in.Hostname,
		IP:         ip,
		Project:    "Default Project",
		Task:       "Default Task",
	}
	if err := st.InsertSession(ctx, &session); err != nil {
		respondStoreError(c, err)
		return
	}
	c.JSON(http.StatusOK, gin.H{"session_id": session.ID})
}

// EndSession handles POST /internal/agent/session/end.
func (h *MonitoringIngestHandler) EndSession(c *gin.Context) {
	deviceID, orgID, _ := h.agentH.authAgent(c)
	if deviceID == uuid.Nil {
		return
	}
	var in struct {
		SessionID string `json:"session_id" binding:"required"`
		EndedAt   string `json:"ended_at"`
	}
	if err := c.ShouldBindJSON(&in); err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}
	ended := time.Now()
	if in.EndedAt != "" {
		if t, err := time.Parse(time.RFC3339, in.EndedAt); err == nil {
			ended = t
		}
	}
	sid, err := uuid.Parse(in.SessionID)
	if err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": "Invalid session_id"})
		return
	}
	st, ok := eventStore(c, orgID.String())
	if !ok {
		return
	}
	open := true
	if _, err := st.UpdateSessions(c.Request.Context(),
		dataplane.SessionQuery{OrgID: orgID, IDs: []uuid.UUID{sid}, Open: &open},
		map[string]any{"ended_at": ended}); err != nil {
		respondStoreError(c, err)
		return
	}
	c.JSON(http.StatusOK, gin.H{"ended": true})
}

// UploadScreenshot handles POST /internal/agent/screenshot. The image is the
// raw request body; everything else rides in query params so the body stays
// exactly the bytes to store (the same convention the scan endpoints use).
func (h *MonitoringIngestHandler) UploadScreenshot(c *gin.Context) {
	deviceID, orgID, empID := h.agentH.authAgent(c)
	if deviceID == uuid.Nil {
		return
	}

	// Respect the org toggle even if an agent somehow uploads while disabled —
	// don't store screens the company turned off. 409, not 403: agents read
	// a 403 from this API as their own key being revoked and stop enforcing,
	// and an agent can upload one last screenshot before it learns that
	// screenshots were switched off.
	if !screenshotSettingsFor(h.db, orgID).Enabled {
		c.JSON(http.StatusConflict, gin.H{"error": "Screenshot capture is disabled for this organization"})
		return
	}

	data, err := readLimited(c.Request.Body, h.maxSize)
	if err != nil {
		c.JSON(http.StatusRequestEntityTooLarge, gin.H{"error": "Image too large"})
		return
	}
	if len(data) == 0 {
		c.JSON(http.StatusBadRequest, gin.H{"error": "Empty image"})
		return
	}

	q := c.Request.URL.Query()
	capturedAt := parseTimeOr(q.Get("captured_at"), time.Now())
	intervalStart := parseTimeOr(q.Get("interval_start"), capturedAt)
	intervalEnd := parseTimeOr(q.Get("interval_end"), capturedAt)

	var sessionID *uuid.UUID
	if sid, err := uuid.Parse(q.Get("session_id")); err == nil {
		sessionID = &sid
	}

	intervalSeconds := atoiOr(q.Get("interval_seconds"), int(intervalEnd.Sub(intervalStart).Seconds()))
	activeSeconds := atoiOr(q.Get("active_seconds"), 0)
	percent := atoiOr(q.Get("activity_percent"), 0)
	if percent == 0 && intervalSeconds > 0 {
		percent = clampPercent(activeSeconds * 100 / intervalSeconds)
	}

	settings := screenshotSettingsFor(h.db, orgID)
	state := "active"
	if percent < settings.IdleThresholdPercent {
		state = "idle"
	}

	// Resolved before the image is stored, so an unreachable company
	// database doesn't leave an orphaned image in its bucket.
	st, ok := eventStore(c, orgID.String())
	if !ok {
		return
	}
	ctx := c.Request.Context()

	// Key layout groups by org/employee/day so retention and per-person
	// listing are cheap prefix scans.
	key := screenshotKey(orgID, empID, capturedAt)
	contentType := q.Get("content_type")
	if contentType == "" {
		contentType = "image/webp"
	}
	storedKey, err := dataplane.PutFile(ctx, orgID, key, contentType, data)
	if err != nil {
		if errors.Is(err, dataplane.ErrUnavailable) {
			respondStoreError(c, err)
			return
		}
		c.JSON(http.StatusBadGateway, gin.H{"error": "Failed to store the image"})
		return
	}

	shot := models.Screenshot{
		OrgID:           orgID,
		EmployeeID:      empID,
		DeviceID:        &deviceID,
		SessionID:       sessionID,
		CapturedAt:      capturedAt,
		IntervalStart:   intervalStart,
		IntervalEnd:     intervalEnd,
		StorageKey:      storedKey,
		Width:           atoiOr(q.Get("width"), 0),
		Height:          atoiOr(q.Get("height"), 0),
		Bytes:           len(data),
		ActivityPercent: percent,
		ActiveSeconds:   activeSeconds,
		IntervalSeconds: intervalSeconds,
		KeyboardCount:   atoiOr(q.Get("keyboard"), 0),
		MouseCount:      atoiOr(q.Get("mouse"), 0),
		ScrollCount:     atoiOr(q.Get("scroll"), 0),
		State:           state,
		OpenApps:        parseOpenApps(q.Get("open_apps")),
	}
	if err := st.InsertScreenshot(ctx, &shot); err != nil {
		_ = dataplane.DeleteFile(context.Background(), orgID, storedKey)
		respondStoreError(c, err)
		return
	}

	if sessionID != nil {
		refreshSessionRollup(ctx, st, *sessionID)
	}

	c.JSON(http.StatusOK, gin.H{"screenshot_id": shot.ID, "activity_percent": percent})
}

// maxOpenApps bounds what one upload can record. The agent already caps its
// own list; this is the server not trusting it, since the value lands in a
// jsonb column that a dashboard renders.
const maxOpenApps = 20

// parseOpenApps turns the agent's comma-separated list into the stored slice.
//
// Returns nil rather than an empty slice when there is nothing, so the column
// stays JSON null and the dashboard's "no app list for this capture" branch is
// the same one it takes for every screenshot recorded before this existed.
func parseOpenApps(raw string) []string {
	if strings.TrimSpace(raw) == "" {
		return nil
	}
	seen := make(map[string]bool)
	var out []string
	for _, part := range strings.Split(raw, ",") {
		name := strings.TrimSpace(part)
		if name == "" || seen[strings.ToLower(name)] {
			continue
		}
		seen[strings.ToLower(name)] = true
		if len(name) > 60 {
			name = name[:60]
		}
		out = append(out, name)
		if len(out) >= maxOpenApps {
			break
		}
	}
	return out
}

// refreshSessionRollup recomputes the session's totals from its screenshots so
// list views never have to aggregate on read.
func refreshSessionRollup(ctx context.Context, st dataplane.Store, sessionID uuid.UUID) {
	agg, err := st.SessionRollup(ctx, sessionID)
	if err != nil {
		return
	}
	st.UpdateSessions(ctx, dataplane.SessionQuery{IDs: []uuid.UUID{sessionID}}, map[string]any{
		"screenshot_count": agg.Count,
		"active_seconds":   agg.Active,
		"tracked_seconds":  agg.Tracked,
		"avg_activity":     agg.AvgActivity,
	})
}

func screenshotKey(orgID uuid.UUID, empID *uuid.UUID, at time.Time) string {
	emp := "unassigned"
	if empID != nil {
		emp = empID.String()
	}
	return "screenshots/" + orgID.String() + "/" + emp + "/" +
		at.UTC().Format("2006/01/02") + "/" + uuid.NewString() + ".webp"
}
