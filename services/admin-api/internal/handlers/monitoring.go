package handlers

import (
	"context"
	"io"
	"log"
	"net/http"
	"strconv"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/google/uuid"
	"gorm.io/gorm"

	"github.com/aavishield/admin-api/internal/dataplane"
	"github.com/aavishield/admin-api/internal/models"
	"github.com/aavishield/admin-api/internal/storage"
)

// MonitoringHandler reads sessions and screenshots from the org's data store
// and signs image links against wherever each image lives (see
// internal/dataplane).
type MonitoringHandler struct {
	db *gorm.DB
}

func NewMonitoringHandler(db *gorm.DB) *MonitoringHandler {
	return &MonitoringHandler{db: db}
}

// ─── small parsing helpers (shared with the ingest handler) ──────────────────

func readLimited(r io.Reader, max int64) ([]byte, error) {
	data, err := io.ReadAll(io.LimitReader(r, max+1))
	if err != nil {
		return nil, err
	}
	if int64(len(data)) > max {
		return nil, io.ErrShortBuffer
	}
	return data, nil
}

func parseTimeOr(v string, fallback time.Time) time.Time {
	if v == "" {
		return fallback
	}
	if t, err := time.Parse(time.RFC3339, v); err == nil {
		return t
	}
	return fallback
}

func atoiOr(v string, fallback int) int {
	if n, err := strconv.Atoi(v); err == nil {
		return n
	}
	return fallback
}

func clampPercent(p int) int {
	if p < 0 {
		return 0
	}
	if p > 100 {
		return 100
	}
	return p
}

// hasPerm reports whether the caller's role carries a permission — used to tell
// the screenshot UI which delete buttons to show, mirroring how the reference
// screen prints "Delete Session: Allowed / Delete Screenshot: Denied".
func hasPerm(c *gin.Context, perm string) bool {
	raw, _ := c.Get("role")
	var role models.UserRole
	switch v := raw.(type) {
	case models.UserRole:
		role = v
	case string:
		role = models.UserRole(v)
	}
	return models.RoleHasPermission(role, perm)
}

// ─── Dashboard read ──────────────────────────────────────────────────────────

type screenshotOut struct {
	ID              uuid.UUID `json:"id"`
	CapturedAt      time.Time `json:"captured_at"`
	IntervalStart   time.Time `json:"interval_start"`
	IntervalEnd     time.Time `json:"interval_end"`
	ImageURL        string    `json:"image_url"`
	Width           int       `json:"width"`
	Height          int       `json:"height"`
	ActivityPercent int       `json:"activity_percent"`
	KeyboardCount   int       `json:"keyboard_count"`
	MouseCount      int       `json:"mouse_count"`
	ScrollCount     int       `json:"scroll_count"`
	State           string    `json:"state"`
	OpenApps        []string  `json:"open_apps"`
	// The employee's own explanation, written from the employee portal.
	EmployeeNote   string     `json:"employee_note,omitempty"`
	EmployeeNoteAt *time.Time `json:"employee_note_at,omitempty"`
}

type sessionOut struct {
	models.WorkSession
	Screenshots []screenshotOut `json:"screenshots"`
}

// assembleSessions attaches each session its screenshots and, crucially,
// rescues screenshots whose session wasn't returned by the window query.
//
// The window query keeps only sessions still active during the day (see
// ActiveAfter). But the agent can keep tagging today's captures with a session
// that ended yesterday, so those screenshots carry a non-nil session_id that
// matches no window session. Without a rescue they are neither in a session nor
// an orphan: they are counted in totals yet never render in the gallery.
//
// lookupSessions fetches sessions by id (ignoring the day window). Any session
// that still can't be found — e.g. deleted — has its screenshots fall through
// to orphans so they render instead of silently vanishing.
func assembleSessions(
	bySession map[uuid.UUID][]screenshotOut,
	orphans []screenshotOut,
	windowSessions []models.WorkSession,
	lookupSessions func(ids []uuid.UUID) ([]models.WorkSession, error),
) ([]sessionOut, []screenshotOut, error) {
	out := make([]sessionOut, 0, len(windowSessions))
	covered := map[uuid.UUID]bool{}
	appendSession := func(ws models.WorkSession) {
		// A session with no screenshots in this window must still carry an
		// array: the dashboards read session.screenshots.length.
		shots := bySession[ws.ID]
		if shots == nil {
			shots = []screenshotOut{}
		}
		out = append(out, sessionOut{WorkSession: ws, Screenshots: shots})
		covered[ws.ID] = true
	}
	for i := range windowSessions {
		appendSession(windowSessions[i])
	}

	var missingIDs []uuid.UUID
	for sid := range bySession {
		if !covered[sid] {
			missingIDs = append(missingIDs, sid)
		}
	}
	if len(missingIDs) > 0 {
		extra, err := lookupSessions(missingIDs)
		if err != nil {
			return nil, nil, err
		}
		for i := range extra {
			appendSession(extra[i])
		}
		for _, sid := range missingIDs {
			if !covered[sid] {
				orphans = append(orphans, bySession[sid]...)
			}
		}
	}
	return out, orphans, nil
}

// timelineSegment is one coloured run on the activity bar.
type timelineSegment struct {
	Start time.Time `json:"start"`
	End   time.Time `json:"end"`
	State string    `json:"state"` // active | idle
}

// Screenshots handles GET /monitoring/screenshots — the TeamLogger-style view:
// every session for one employee on one day, each with its screenshots, plus a
// derived activity timeline and day totals.
//
// The "day" is [date 00:00 + day_reset, +24h) in the requested timezone, so a
// 04:00 day-reset puts the small hours on the previous calendar day exactly as
// the reference UI does.
func (h *MonitoringHandler) Screenshots(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))

	employeeID, err := uuid.Parse(c.Query("employee_id"))
	if err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": "employee_id is required"})
		return
	}
	day, ok := screenshotDay(c, orgID, employeeID)
	if !ok {
		return
	}
	day["permissions"] = gin.H{
		"delete_session":    hasPerm(c, models.PermMonitoringDeleteSes),
		"delete_screenshot": hasPerm(c, models.PermMonitoringDeleteImg),
	}
	c.JSON(http.StatusOK, day)
}

// screenshotDay builds one person's day of sessions and screenshots — the
// shared body of the company's Screenshots view and the employee's own
// read-only view. Reads ?date= (YYYY-MM-DD), ?tz= and ?day_reset= (hour);
// writes the error response itself and returns false on failure.
//
// The "day" is [date 00:00 + day_reset, +24h) in the requested timezone, so a
// 04:00 day-reset puts the small hours on the previous calendar day exactly as
// the reference UI does.
func screenshotDay(c *gin.Context, orgID, employeeID uuid.UUID) (gin.H, bool) {
	loc := time.UTC
	if tz := c.Query("tz"); tz != "" {
		if l, err := time.LoadLocation(tz); err == nil {
			loc = l
		}
	}
	dayReset := atoiOr(c.Query("day_reset"), 0)
	if dayReset < 0 || dayReset > 23 {
		dayReset = 0
	}

	base, err := time.ParseInLocation("2006-01-02", c.Query("date"), loc)
	if err != nil {
		base = time.Now().In(loc)
		base = time.Date(base.Year(), base.Month(), base.Day(), 0, 0, 0, 0, loc)
	}
	from := base.Add(time.Duration(dayReset) * time.Hour)
	to := from.Add(24 * time.Hour)

	st, ok := eventStore(c, orgID.String())
	if !ok {
		return nil, false
	}
	ctx := c.Request.Context()
	shots, err := st.FindScreenshots(ctx, dataplane.ScreenshotQuery{
		OrgID: orgID, EmployeeID: &employeeID, CapturedSince: from, CapturedBefore: to,
	})
	if err != nil {
		respondStoreError(c, err)
		return nil, false
	}

	// Group by session, minting a signed URL per image. Both start as
	// non-nil: a day with zero orphans should serialize as `[]`, not `null`.
	bySession := map[uuid.UUID][]screenshotOut{}
	orphans := []screenshotOut{}
	for i := range shots {
		s := &shots[i]
		// Empty when the image's bucket can't be reached; the card then shows
		// its "image unavailable" state rather than a broken link.
		url, _ := dataplane.SignedURL(ctx, orgID, s.StorageKey, 15*time.Minute)
		out := screenshotOut{
			ID: s.ID, CapturedAt: s.CapturedAt,
			IntervalStart: s.IntervalStart, IntervalEnd: s.IntervalEnd,
			ImageURL: url, Width: s.Width, Height: s.Height,
			ActivityPercent: s.ActivityPercent,
			KeyboardCount:   s.KeyboardCount, MouseCount: s.MouseCount, ScrollCount: s.ScrollCount,
			State: s.State, OpenApps: s.OpenApps,
			EmployeeNote: s.EmployeeNote, EmployeeNoteAt: s.EmployeeNoteAt,
		}
		if s.SessionID != nil {
			bySession[*s.SessionID] = append(bySession[*s.SessionID], out)
		} else {
			orphans = append(orphans, out)
		}
	}

	sessions, err := st.FindSessions(ctx, dataplane.SessionQuery{
		OrgID: orgID, EmployeeID: &employeeID, StartedBefore: to, ActiveAfter: from,
	})
	if err != nil {
		respondStoreError(c, err)
		return nil, false
	}

	out, orphans, err := assembleSessions(bySession, orphans, sessions, func(ids []uuid.UUID) ([]models.WorkSession, error) {
		return st.FindSessions(ctx, dataplane.SessionQuery{OrgID: orgID, IDs: ids})
	})
	if err != nil {
		respondStoreError(c, err)
		return nil, false
	}

	// Day totals + timeline from all of the day's screenshots.
	timeline := buildTimeline(shots, from, to)
	var activeSeconds, trackedSeconds int
	for i := range shots {
		activeSeconds += shots[i].ActiveSeconds
		trackedSeconds += shots[i].IntervalSeconds
	}
	avg := 0
	if trackedSeconds > 0 {
		avg = clampPercent(activeSeconds * 100 / trackedSeconds)
	}

	return gin.H{
		"window":   gin.H{"from": from, "to": to, "day_reset": dayReset, "timezone": loc.String()},
		"sessions": out,
		"orphans":  orphans, // screenshots without a session (shouldn't normally happen)
		"timeline": timeline,
		"totals": gin.H{
			"screenshots":     len(shots),
			"active_seconds":  activeSeconds,
			"tracked_seconds": trackedSeconds,
			"avg_activity":    avg,
		},
	}, true
}

// buildTimeline collapses per-screenshot intervals into contiguous coloured
// runs, so the bar shows a handful of segments rather than one per shot.
func buildTimeline(shots []models.Screenshot, from, to time.Time) []timelineSegment {
	segs := make([]timelineSegment, 0)
	for i := range shots {
		s := &shots[i]
		start, end := s.IntervalStart, s.IntervalEnd
		if !end.After(start) {
			continue
		}
		if len(segs) > 0 {
			last := &segs[len(segs)-1]
			// Merge when the same state runs on with no meaningful gap.
			if last.State == s.State && start.Sub(last.End) <= 90*time.Second {
				if end.After(last.End) {
					last.End = end
				}
				continue
			}
		}
		segs = append(segs, timelineSegment{Start: start, End: end, State: s.State})
	}
	return segs
}

// Employees handles GET /monitoring/employees — the picker for the screenshots
// view: everyone who has any monitoring data, so the dropdown isn't cluttered
// with people who were never captured.
func (h *MonitoringHandler) Employees(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))

	st, ok := eventStore(c, orgID.String())
	if !ok {
		return
	}
	ids, err := st.ScreenshotEmployees(c.Request.Context(), orgID)
	if err != nil {
		respondStoreError(c, err)
		return
	}

	var employees []models.Employee
	if len(ids) > 0 {
		h.db.Where("id IN ?", ids).Order("first_name ASC").Find(&employees)
	}
	c.JSON(http.StatusOK, gin.H{"employees": employees})
}

// DeleteSession handles DELETE /monitoring/sessions/:id — removes the session
// and its screenshots (rows and objects).
func (h *MonitoringHandler) DeleteSession(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))

	sid, err := uuid.Parse(c.Param("id"))
	if err != nil {
		c.JSON(http.StatusNotFound, gin.H{"error": "Session not found"})
		return
	}
	st, ok := eventStore(c, orgID.String())
	if !ok {
		return
	}
	ctx := c.Request.Context()
	found, err := st.FindSessions(ctx, dataplane.SessionQuery{OrgID: orgID, IDs: []uuid.UUID{sid}})
	if err != nil {
		respondStoreError(c, err)
		return
	}
	if len(found) == 0 {
		c.JSON(http.StatusNotFound, gin.H{"error": "Session not found"})
		return
	}

	shots, err := st.FindScreenshots(ctx, dataplane.ScreenshotQuery{OrgID: orgID, SessionID: &sid})
	if err != nil {
		respondStoreError(c, err)
		return
	}
	for i := range shots {
		deleteObject(ctx, orgID, shots[i].StorageKey)
	}
	if _, err := st.DeleteScreenshots(ctx, dataplane.ScreenshotQuery{OrgID: orgID, SessionID: &sid}); err != nil {
		respondStoreError(c, err)
		return
	}
	if _, err := st.DeleteSessions(ctx, dataplane.SessionQuery{OrgID: orgID, IDs: []uuid.UUID{sid}}); err != nil {
		respondStoreError(c, err)
		return
	}

	c.JSON(http.StatusOK, gin.H{"message": "Session and its screenshots removed"})
}

// DeleteScreenshot handles DELETE /monitoring/screenshots/:id.
func (h *MonitoringHandler) DeleteScreenshot(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))

	id, err := uuid.Parse(c.Param("id"))
	if err != nil {
		c.JSON(http.StatusNotFound, gin.H{"error": "Screenshot not found"})
		return
	}
	st, ok := eventStore(c, orgID.String())
	if !ok {
		return
	}
	ctx := c.Request.Context()
	found, err := st.FindScreenshots(ctx, dataplane.ScreenshotQuery{OrgID: orgID, IDs: []uuid.UUID{id}})
	if err != nil {
		respondStoreError(c, err)
		return
	}
	if len(found) == 0 {
		c.JSON(http.StatusNotFound, gin.H{"error": "Screenshot not found"})
		return
	}
	shot := found[0]
	deleteObject(ctx, orgID, shot.StorageKey)
	if _, err := st.DeleteScreenshots(ctx, dataplane.ScreenshotQuery{OrgID: orgID, IDs: []uuid.UUID{id}}); err != nil {
		respondStoreError(c, err)
		return
	}
	if shot.SessionID != nil {
		refreshSessionRollup(ctx, st, *shot.SessionID)
	}
	c.JSON(http.StatusOK, gin.H{"message": "Screenshot removed"})
}

// deleteObject best-effort removes the stored image. A storage miss must not
// block the row deletion — the row is the record of truth for the UI.
func deleteObject(ctx context.Context, orgID uuid.UUID, key string) {
	if err := dataplane.DeleteFile(ctx, orgID, key); err != nil {
		log.Printf("screenshot image %s not deleted: %v", key, err)
	}
}

// ─── Settings ────────────────────────────────────────────────────────────────

// GetSettings handles GET /monitoring/settings.
func (h *MonitoringHandler) GetSettings(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))
	s := screenshotSettingsFor(h.db, orgID)
	kind := dataplane.PrimaryFiles().Kind()
	if r, err := dataplane.Residency(c.Request.Context(), orgID); err == nil && r.FilesActive() {
		kind = "company:" + r.FilesProvider
	}
	c.JSON(http.StatusOK, gin.H{"settings": s, "storage": kind})
}

// UpdateSettings handles PUT /monitoring/settings.
func (h *MonitoringHandler) UpdateSettings(c *gin.Context) {
	orgID, _ := uuid.Parse(c.GetString("scoped_org_id"))

	var in struct {
		Enabled              *bool `json:"enabled"`
		MinIntervalSeconds   *int  `json:"min_interval_seconds"`
		MaxIntervalSeconds   *int  `json:"max_interval_seconds"`
		IdleThresholdPercent *int  `json:"idle_threshold_percent"`
		Blur                 *bool `json:"blur"`
		RetentionDays        *int  `json:"retention_days"`
		PortalHidden         *bool `json:"portal_hidden"`
	}
	if err := c.ShouldBindJSON(&in); err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}

	if in.Enabled != nil && *in.Enabled && screenshotsLockedForTrial(h.db, orgID) {
		c.JSON(http.StatusForbidden, gin.H{"error": "Screenshots switch on once your company moves to a paid plan. They stay off during the free trial."})
		return
	}
	s := screenshotSettingsFor(h.db, orgID)
	if in.Enabled != nil {
		s.Enabled = *in.Enabled
	}
	if in.MinIntervalSeconds != nil {
		s.MinIntervalSeconds = *in.MinIntervalSeconds
	}
	if in.MaxIntervalSeconds != nil {
		s.MaxIntervalSeconds = *in.MaxIntervalSeconds
	}
	if in.IdleThresholdPercent != nil {
		s.IdleThresholdPercent = clampPercent(*in.IdleThresholdPercent)
	}
	if in.Blur != nil {
		s.Blur = *in.Blur
	}
	if in.RetentionDays != nil {
		// 0 means keep forever; a negative number means nothing sensible.
		s.RetentionDays = max(0, *in.RetentionDays)
	}
	if in.PortalHidden != nil {
		s.PortalHidden = *in.PortalHidden
	}

	// Guard rails: a 0-second interval would hammer the agent, and min>max is
	// a foot-gun. Keep at least 20s and a sane ordering.
	if s.MinIntervalSeconds < 20 {
		s.MinIntervalSeconds = 20
	}
	if s.MaxIntervalSeconds < s.MinIntervalSeconds {
		s.MaxIntervalSeconds = s.MinIntervalSeconds
	}

	if err := h.db.Save(&s).Error; err != nil {
		c.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to save settings"})
		return
	}
	c.JSON(http.StatusOK, gin.H{"settings": s})
}

// StartScreenshotRetentionSweep deletes screenshots past each org's retention
// window — the settings screen promises "keep images for N days", so something
// has to enforce it or object storage grows without bound. Runs on a slow
// timer; a missed tick just means images linger a few more hours.
func StartScreenshotRetentionSweep(db *gorm.DB, interval time.Duration) {
	go func() {
		ticker := time.NewTicker(interval)
		for range ticker.C {
			var settings []models.ScreenshotSettings
			db.Where("retention_days > 0").Find(&settings)
			for _, s := range settings {
				sweepScreenshots(context.Background(), s.OrgID, time.Now().AddDate(0, 0, -s.RetentionDays))
			}
		}
	}()
}

// sweepScreenshots applies one org's retention wherever its screenshots live.
// The company chose the retention period, so it is enforced in its own
// storage too.
func sweepScreenshots(ctx context.Context, orgID uuid.UUID, cutoff time.Time) {
	st, err := dataplane.Events(ctx, orgID)
	if err != nil {
		return // unreachable company store: try again next sweep
	}
	old, err := st.FindScreenshots(ctx, dataplane.ScreenshotQuery{OrgID: orgID, CapturedBefore: cutoff, Limit: 2000})
	if err != nil || len(old) == 0 {
		return
	}
	ids := make([]uuid.UUID, 0, len(old))
	for i := range old {
		deleteObject(ctx, orgID, old[i].StorageKey)
		ids = append(ids, old[i].ID)
	}
	st.DeleteScreenshots(ctx, dataplane.ScreenshotQuery{OrgID: orgID, IDs: ids})
	// Drop sessions that ended before the cutoff and have no images left.
	st.DeleteSessions(ctx, dataplane.SessionQuery{OrgID: orgID, EndedBefore: cutoff, NoScreenshots: true})
}

// StartStaleSessionSweep closes any WorkSession stuck open (ended_at still
// nil) long after it actually went quiet — the same shape as
// StartDeviceOfflineSweep and for the identical underlying reason: nothing
// ends a session when the agent stops abruptly (killed, crashed, machine
// slept/lost power, reinstalled). end_session() only ever runs from inside
// a still-running process (screenshot.rs's own gate check, or a graceful
// Disconnect); anything else and the row is left showing "live" forever —
// reproduced for real during a day of repeated reinstalls: seven separate
// sessions, all reading "→ live" hours later, only one of them actually
// still running.
//
// UpdatedAt is the signal, not StartedAt: every screenshot that lands rolls
// ScreenshotCount/ActiveSeconds/etc into this row (see the ingest handler),
// which bumps updated_at — so it tracks the session's last real activity,
// not just when it began. Closed at that last-known-activity time, not
// "now", so the duration shown reflects when work actually stopped rather
// than whenever this sweep happened to notice.
// StaleSessionAfter is how long a WorkSession may go without being
// written to before it counts as abandoned.
//
// Shared deliberately by the two places that need the same answer to
// "is this session still someone's current one": this sweep, which closes
// it once nothing has touched it for this long, and StartSession, which
// resumes it rather than opening a second one while something still is.
// Split into two constants they would drift, and the gap between them
// would be a window where a restart neither resumes the old session nor
// gets a clean new one.
//
// Sized to outlast the default screenshot interval (up to 420s) plus a
// missed cycle, without leaving a genuinely dead session reading "live"
// for the rest of the day.
const StaleSessionAfter = 15 * time.Minute

func StartStaleSessionSweep(db *gorm.DB, interval, staleAfter time.Duration) {
	sweep := func() {
		ctx := context.Background()
		cutoff := time.Now().Add(-staleAfter)
		closeStale(ctx, dataplane.Primary(), uuid.Nil, cutoff)
		// Companies on their own database: same rule, in their database.
		orgs, _ := dataplane.TenantOrgs(ctx)
		for _, org := range orgs {
			if st, err := dataplane.Events(ctx, org); err == nil {
				closeStale(ctx, st, org, cutoff)
			}
		}
	}
	go func() {
		sweep() // don't leave today's already-stale sessions open for a full interval
		ticker := time.NewTicker(interval)
		for range ticker.C {
			sweep()
		}
	}()
}

func closeStale(ctx context.Context, st dataplane.Store, orgID uuid.UUID, cutoff time.Time) {
	open := true
	stale, err := st.FindSessions(ctx, dataplane.SessionQuery{OrgID: orgID, Open: &open, UpdatedBefore: cutoff, Limit: 1000})
	if err != nil {
		return
	}
	for i := range stale {
		st.UpdateSessions(ctx, dataplane.SessionQuery{IDs: []uuid.UUID{stale[i].ID}, Open: &open},
			map[string]any{"ended_at": stale[i].UpdatedAt})
	}
}

// ─── Public media route (local backend only) ─────────────────────────────────

// ServeMedia handles GET /media/screenshot?key=&exp=&sig= — a public,
// HMAC-signed route so an <img> can load a locally-stored screenshot without
// an Authorization header. R2 never uses this; its signed URLs point straight
// at the bucket.
func ServeMedia(c *gin.Context) {
	key := c.Query("key")
	sig := c.Query("sig")
	exp, _ := strconv.ParseInt(c.Query("exp"), 10, 64)
	if key == "" || sig == "" || !storage.VerifyLocalToken(key, sig, exp) {
		c.String(http.StatusForbidden, "invalid or expired link")
		return
	}
	store := storage.New()
	rc, contentType, err := store.Open(c.Request.Context(), key)
	if err != nil {
		c.String(http.StatusNotFound, "not found")
		return
	}
	defer rc.Close()
	c.Header("Cache-Control", "private, max-age=900")
	c.Header("Content-Type", contentType)
	_, _ = io.Copy(c.Writer, rc)
}
