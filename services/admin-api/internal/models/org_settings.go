package models

import (
	"encoding/json"

	"gorm.io/gorm"
)

// MergeOrgSettings writes the given keys into organizations.settings in one
// statement, leaving every other key exactly as the database has it.
//
// Writing the whole map back instead (load org, change a key, save settings)
// loses updates: the background notifier and lifecycle runner hold an org
// loaded minutes earlier, and saving their copy silently undid whatever an
// admin changed in the meantime — notification preferences, the block page,
// the org-wide 2FA rule.
func MergeOrgSettings(db *gorm.DB, orgID any, kv map[string]any) error {
	patch, err := json.Marshal(kv)
	if err != nil {
		return err
	}
	return db.Model(&Organization{}).Where("id = ?", orgID).
		Update("settings", gorm.Expr(
			"(CASE WHEN jsonb_typeof(settings) = 'object' THEN settings ELSE '{}'::jsonb END) || ?::jsonb",
			string(patch))).Error
}
