package database

import (
	"log"
	"strings"

	"github.com/aavishield/admin-api/internal/models"
	"gorm.io/gorm"
)

// BackfillBundleProcessNames gives applications added from a Mac's inventory
// the process names the agent needs on Windows and Linux. Those entries were
// created with only macOS identifiers (bundle id, /applications/x.app), so a
// block on them never fired on any other platform. New entries get the names
// when they are created (handlers.processNamesFor); this fixes the ones made
// before. Idempotent: it only touches entries that still have no names.
func BackfillBundleProcessNames(db *gorm.DB) error {
	var apps []models.ManagedApplication
	if err := db.Where("org_id IS NOT NULL AND source = ?", "inventory").Find(&apps).Error; err != nil {
		return err
	}
	fixed := 0
	for _, app := range apps {
		if len(app.ProcessNames) > 0 {
			continue
		}
		var names []string
		for _, p := range app.PathPatterns {
			if names = BundleProcessNames(p); names != nil {
				break
			}
		}
		if names == nil {
			continue
		}
		app.ProcessNames = names
		// Through the struct, so the column's JSON serializer applies.
		if err := db.Model(&app).Select("process_names").Updates(&app).Error; err != nil {
			return err
		}
		fixed++
	}
	if fixed > 0 {
		log.Printf("app control: added process names to %d application(s) seen only on macOS", fixed)
	}
	return nil
}

// BundleProcessNames turns a macOS bundle path ("/Applications/VLC.app") into
// the executable names the same app has elsewhere: vlc and vlc.exe. Nil for
// anything that isn't a .app path.
func BundleProcessNames(path string) []string {
	p := strings.TrimRight(strings.TrimSpace(path), "/\\")
	if !strings.HasSuffix(strings.ToLower(p), ".app") {
		return nil
	}
	if i := strings.LastIndexAny(p, "/\\"); i >= 0 {
		p = p[i+1:]
	}
	name := strings.ToLower(strings.TrimSpace(p[:len(p)-len(".app")]))
	if name == "" {
		return nil
	}
	return []string{name, name + ".exe"}
}
