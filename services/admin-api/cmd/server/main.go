package main

import (
	"context"
	"fmt"
	"log"
	"os"

	"time"

	"github.com/joho/godotenv"
	"github.com/redis/go-redis/v9"
	"gorm.io/gorm"

	"github.com/aavishield/admin-api/internal/database"
	"github.com/aavishield/admin-api/internal/dataplane"
	"github.com/aavishield/admin-api/internal/handlers"
	"github.com/aavishield/admin-api/internal/lifecycle"
	"github.com/aavishield/admin-api/internal/mailer"
	"github.com/aavishield/admin-api/internal/middleware"
	"github.com/aavishield/admin-api/internal/mitm"
	"github.com/aavishield/admin-api/internal/notifier"
	"github.com/aavishield/admin-api/internal/retention"
	"github.com/aavishield/admin-api/internal/riskengine"
	"github.com/aavishield/admin-api/internal/router"
	"github.com/aavishield/admin-api/internal/secrets"
	"github.com/aavishield/admin-api/internal/tracing"
)

func main() {
	// Load .env in development
	if os.Getenv("APP_ENV") != "production" {
		_ = godotenv.Load("../../.env")
		_ = godotenv.Load(".env")
	}

	secrets.MustBeStrongInProduction()

	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "seed":
			runSeed()
			return
		case "rekey-ca":
			runRekeyCA()
			return
		}
	}

	shutdownTracing := tracing.Init("admin-api")
	defer shutdownTracing(context.Background())

	db, rdb, err := connectStores()
	if err != nil {
		log.Fatal(err)
	}

	// Where each organization's employee data lives: Aavishield's database
	// and bucket, or the company's own (data residency). Must come before
	// anything below that reads or writes activity, sessions or screenshots.
	dataplane.Init(db, rdb)
	// Delivers events held while a company's own database was unreachable,
	// and re-tests every connected company store, emailing its admins when
	// one stops (or starts again) answering.
	dataplane.StartSpoolFlusher()
	dataplane.StartHealthChecks(5 * time.Minute)

	// Risk engine: sync free/open threat-intel feeds every 6h, and assess
	// newly-seen domains every 15s so a malicious site gets auto-blocked
	// shortly after its first sighting (see riskengine/worker.go for why the
	// very first visit itself can't be pre-emptively blocked this way).
	riskengine.StartFeedSyncLoop(db, 6*time.Hour)
	riskengine.NewAssessmentWorker(db, 15*time.Second, 24*time.Hour).Start()

	// Devices miss 3 heartbeats (60s each) in a row before being swept
	// offline — abrupt agent death (crash, force-quit) never calls
	// ReportOffline directly, so this is what actually catches it.
	handlers.StartDeviceOfflineSweep(db, 30*time.Second, 180*time.Second)

	// Enforce screenshot retention (settings promise "keep for N days").
	handlers.StartScreenshotRetentionSweep(db, 6*time.Hour)

	// Closes a work session left open by an agent that stopped without a
	// graceful Disconnect (killed, crashed, reinstalled) — same reasoning
	// as StartDeviceOfflineSweep just above. 15 minutes comfortably covers
	// the default screenshot interval (up to 420s) plus a missed cycle,
	// without being so long that a genuinely dead session sits reading
	// "live" for the rest of the day.
	handlers.StartStaleSessionSweep(db, 5*time.Minute, handlers.StaleSessionAfter)

	// Enforce the platform's data_retention setting for activity events and
	// audit log rows — without this the setting would just be a UI that
	// doesn't do anything.
	retention.StartDataRetentionSweep(db, 24*time.Hour)

	// ClamAV may still be downloading its virus DB on first boot — don't
	// block startup on it, just retry a few times and log clearly either way
	// so it's obvious from the logs whether file-download scanning is live.
	go func() {
		for i := 0; i < 10; i++ {
			if err := riskengine.Ping(); err == nil {
				log.Println("🛡️  ClamAV reachable — file download scanning active")
				return
			}
			time.Sleep(15 * time.Second)
		}
		log.Println("⚠️  ClamAV unreachable after startup retries — file downloads will be relayed unscanned (fail-open)")
	}()

	// Build and run router
	// Email: transactional messages are queued by handlers; the notifier owns
	// the scheduled ones (incident digests, inactivity notices, weekly summary).
	mailer.Init()
	notifier.New(db).Start(1 * time.Hour)
	// Self-serve funnel clock: demo reminders, trial reminders and expiry,
	// renewal invoices. Runs even without email, since expiry changes state.
	funnel := lifecycle.New(db)
	funnel.OnExpire = middleware.ForgetOrgStatus
	funnel.Start(5 * time.Minute)
	// Replies to ticket emails come back into the support mailbox; this reads
	// them over IMAP and adds them to the right ticket.
	handlers.StartTicketMailPoller(db)

	r := router.Setup(db, rdb)

	port := os.Getenv("ADMIN_API_PORT")
	if port == "" {
		port = "6000"
	}

	log.Printf("🚀 Aavishield Admin API running on :%s", port)
	if err := r.Run(":" + port); err != nil {
		log.Fatalf("Failed to start server: %v", err)
	}
}

func connectStores() (*gorm.DB, *redis.Client, error) {
	db, err := database.ConnectPostgres()
	if err != nil {
		return nil, nil, fmt.Errorf("failed to connect to PostgreSQL: %w", err)
	}

	rdb, err := database.ConnectRedis()
	if err != nil {
		return nil, nil, fmt.Errorf("failed to connect to Redis: %w", err)
	}

	if err := database.AutoMigrate(db); err != nil {
		return nil, nil, fmt.Errorf("failed to run migrations: %w", err)
	}

	if err := database.DedupeDevices(db); err != nil {
		return nil, nil, fmt.Errorf("failed to dedupe devices: %w", err)
	}

	if err := database.MigrateUserRoles(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate user roles: %w", err)
	}

	if err := database.MigrateOrgStatuses(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate organization statuses: %w", err)
	}
	database.MigrateDemoSlotIndex(db)

	if err := database.MigrateEventTypes(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate event types: %w", err)
	}

	if err := database.MigrateCategoryDomainIndexes(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate category domain indexes: %w", err)
	}

	if err := database.MigrateScreenshotsDefaultOn(db); err != nil {
		log.Fatalf("Screenshot default migration failed: %v", err)
	}

	// Runs after the schema is in place and before the API starts serving, so
	// no request can read a row this is about to delete.
	if err := database.PurgeAllowedEvents(db); err != nil {
		log.Printf("⚠️  Could not purge historical allowed events: %v", err)
	}

	if err := database.BackfillEventDedupeKeys(db); err != nil {
		log.Printf("⚠️  Could not backfill event dedupe keys: %v", err)
	}

	if err := database.MigrateAppControlIndexes(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate application control indexes: %w", err)
	}

	if err := database.MigrateSupportTickets(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate support tickets: %w", err)
	}

	if err := database.MigrateAccessRequests(db); err != nil {
		return nil, nil, fmt.Errorf("failed to migrate access requests: %w", err)
	}

	// Category domain lists are real product config (needed for category-based
	// policy blocking), not dev-only fixture data — unlike SeedDevData below,
	// this runs in every environment, including production.
	if err := database.SeedDomainCategories(db); err != nil {
		return nil, nil, fmt.Errorf("failed to seed domain categories: %w", err)
	}

	// Same reasoning for the application catalog: application control can only
	// act on software the catalog describes.
	if err := database.SeedApplications(db); err != nil {
		return nil, nil, fmt.Errorf("failed to seed applications: %w", err)
	}
	if err := database.BackfillBundleProcessNames(db); err != nil {
		log.Printf("Warning: could not backfill app process names: %v", err)
	}

	// Starter blog posts and knowledge hub articles for the marketing site.
	// Insert-only: edits made in the superadmin panel are never overwritten.
	if err := database.SeedContent(db); err != nil {
		return nil, nil, fmt.Errorf("failed to seed website content: %w", err)
	}
	// Website pricing plans, insert-only like the content above.
	if err := database.SeedPricingPlans(db); err != nil {
		return nil, nil, fmt.Errorf("failed to seed pricing plans: %w", err)
	}

	// Dev seed data ships well-known default-password accounts (admin@acme.com
	// etc.). It is gated on an explicit opt-in, not merely on APP_ENV, so a
	// non-production-but-internet-reachable environment can never stand up with
	// those credentials by accident.
	if os.Getenv("APP_ENV") != "production" && os.Getenv("SEED_DEV_DATA") == "true" {
		if err := database.SeedDevData(db); err != nil {
			return nil, nil, fmt.Errorf("failed to seed development data: %w", err)
		}
	}

	return db, rdb, nil
}

func runSeed() {
	db, _, err := connectStores()
	if err != nil {
		log.Fatal(err)
	}
	_ = db
	log.Println("Seed complete")
}

// runRekeyCA re-seals every org CA private key after CA_KEY_ENCRYPTION_KEY is
// rotated: run it once with the new key as CA_KEY_ENCRYPTION_KEY and the
// outgoing one as CA_KEY_ENCRYPTION_KEY_PREVIOUS, before admin-api serves on
// the new key.
func runRekeyCA() {
	db, err := database.ConnectPostgres()
	if err != nil {
		log.Fatalf("rekey-ca: %v", err)
	}
	n, err := mitm.RekeyAll(db, os.Getenv("CA_KEY_ENCRYPTION_KEY_PREVIOUS"))
	if err != nil {
		log.Fatalf("rekey-ca: nothing changed: %v", err)
	}
	log.Printf("rekey-ca: re-sealed %d org CA key(s)", n)
}
