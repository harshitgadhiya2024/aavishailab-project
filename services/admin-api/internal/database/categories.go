package database

import (
	_ "embed"
	"encoding/json"
	"fmt"
	"log"

	"github.com/aavishield/admin-api/internal/models"
	"gorm.io/gorm"
)

//go:embed config/domain_categories.json
var domainCategoriesJSON []byte

type categoryConfig struct {
	Slug        string   `json:"slug"`
	Name        string   `json:"name"`
	Description string   `json:"description"`
	RiskLevel   int      `json:"risk_level"`
	Color       string   `json:"color"`
	Domains     []string `json:"domains"`
}

type domainCategoriesFile struct {
	Categories []categoryConfig `json:"categories"`
}

// SeedDomainCategories loads internal/database/config/domain_categories.json
// and upserts each category (find-or-create by slug, so it merges cleanly
// with whatever seedURLCategories in seed.go already created in dev) plus
// its member domains into category_domains. Unlike SeedDevData, this runs
// unconditionally on every boot regardless of APP_ENV — category-based
// policy blocking needs this data to exist in production too, not just for
// local development.
func SeedDomainCategories(db *gorm.DB) error {
	var file domainCategoriesFile
	if err := json.Unmarshal(domainCategoriesJSON, &file); err != nil {
		return fmt.Errorf("failed to parse domain_categories.json: %w", err)
	}

	domainCount := 0
	for _, cfg := range file.Categories {
		var category models.URLCategory
		err := db.Where("slug = ?", cfg.Slug).First(&category).Error
		if err == gorm.ErrRecordNotFound {
			category = models.URLCategory{
				Name:        cfg.Name,
				Slug:        cfg.Slug,
				Description: cfg.Description,
				RiskLevel:   cfg.RiskLevel,
				Color:       cfg.Color,
			}
			if err := db.Create(&category).Error; err != nil {
				return fmt.Errorf("failed to create category %q: %w", cfg.Slug, err)
			}
		} else if err != nil {
			return fmt.Errorf("failed to look up category %q: %w", cfg.Slug, err)
		}

		// One read of what is already there and one batched insert per
		// category: the lists run to a hundred or more domains each, and a
		// query per domain made every boot slow.
		var existing []string
		if err := db.Model(&models.CategoryDomain{}).
			Where("category_id = ? AND org_id IS NULL", category.ID).
			Pluck("domain", &existing).Error; err != nil {
			return fmt.Errorf("failed to load domains of category %q: %w", cfg.Slug, err)
		}
		have := make(map[string]bool, len(existing))
		for _, d := range existing {
			have[d] = true
		}
		var missing []models.CategoryDomain
		for _, domain := range cfg.Domains {
			if have[domain] {
				continue
			}
			have[domain] = true
			missing = append(missing, models.CategoryDomain{
				CategoryID: category.ID,
				Domain:     domain,
				Source:     "seed",
			})
		}
		if len(missing) > 0 {
			if err := db.CreateInBatches(missing, 200).Error; err != nil {
				return fmt.Errorf("failed to seed domains of category %q: %w", cfg.Slug, err)
			}
			domainCount += len(missing)
		}
	}

	if domainCount > 0 {
		log.Printf("✅ Seeded %d new category domain(s) across %d categories", domainCount, len(file.Categories))
	}
	return nil
}
