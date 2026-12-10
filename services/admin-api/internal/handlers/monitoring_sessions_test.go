package handlers

import (
	"testing"

	"github.com/aavishield/admin-api/internal/models"
	"github.com/google/uuid"
)

// A screenshot tagged with a session that the day-window query didn't return
// (classic case: the agent kept reusing yesterday's session for today's
// captures) must still render — attached to that session once it's looked up by
// id — rather than being counted in totals yet dropped from the gallery.
func TestAssembleSessionsRescuesStaleSessionScreenshots(t *testing.T) {
	stale := uuid.New()
	shot := screenshotOut{ID: uuid.New()}
	bySession := map[uuid.UUID][]screenshotOut{stale: {shot}}

	var lookedUp []uuid.UUID
	out, orphans, err := assembleSessions(bySession, []screenshotOut{}, nil,
		func(ids []uuid.UUID) ([]models.WorkSession, error) {
			lookedUp = ids
			return []models.WorkSession{{Base: models.Base{ID: stale}}}, nil
		})
	if err != nil {
		t.Fatal(err)
	}
	if len(lookedUp) != 1 || lookedUp[0] != stale {
		t.Fatalf("expected the stale session id to be looked up, got %v", lookedUp)
	}
	if len(out) != 1 {
		t.Fatalf("expected 1 session in output, got %d", len(out))
	}
	if out[0].ID != stale || len(out[0].Screenshots) != 1 || out[0].Screenshots[0].ID != shot.ID {
		t.Fatalf("screenshot was not attached to its rescued session: %+v", out[0])
	}
	if len(orphans) != 0 {
		t.Fatalf("a found session's screenshots must not become orphans, got %d", len(orphans))
	}
}

// If a screenshot's session can't be found at all (e.g. it was deleted), the
// screenshot must fall through to orphans so it still renders.
func TestAssembleSessionsOrphansUnknownSession(t *testing.T) {
	gone := uuid.New()
	shot := screenshotOut{ID: uuid.New()}
	bySession := map[uuid.UUID][]screenshotOut{gone: {shot}}

	out, orphans, err := assembleSessions(bySession, []screenshotOut{}, nil,
		func(ids []uuid.UUID) ([]models.WorkSession, error) {
			return nil, nil // not found
		})
	if err != nil {
		t.Fatal(err)
	}
	if len(out) != 0 {
		t.Fatalf("expected no sessions, got %d", len(out))
	}
	if len(orphans) != 1 || orphans[0].ID != shot.ID {
		t.Fatalf("expected the screenshot to become an orphan, got %v", orphans)
	}
}

// Window sessions are preserved and keep a non-nil screenshots array even when
// they have no screenshots in the window; no spurious id lookup is made.
func TestAssembleSessionsKeepsWindowSessionsAndSkipsLookup(t *testing.T) {
	s1 := uuid.New()
	s2 := uuid.New()
	shot := screenshotOut{ID: uuid.New()}
	bySession := map[uuid.UUID][]screenshotOut{s1: {shot}}
	window := []models.WorkSession{{Base: models.Base{ID: s1}}, {Base: models.Base{ID: s2}}}

	lookupCalled := false
	out, orphans, err := assembleSessions(bySession, []screenshotOut{}, window,
		func(ids []uuid.UUID) ([]models.WorkSession, error) {
			lookupCalled = true
			return nil, nil
		})
	if err != nil {
		t.Fatal(err)
	}
	if lookupCalled {
		t.Fatal("no lookup should happen when every screenshot's session is in the window")
	}
	if len(out) != 2 {
		t.Fatalf("expected both window sessions, got %d", len(out))
	}
	for _, s := range out {
		if s.Screenshots == nil {
			t.Fatalf("session %s must carry a non-nil screenshots array", s.ID)
		}
	}
	if len(orphans) != 0 {
		t.Fatalf("expected no orphans, got %d", len(orphans))
	}
}
