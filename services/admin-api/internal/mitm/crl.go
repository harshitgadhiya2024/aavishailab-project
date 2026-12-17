package mitm

import (
	"crypto/rand"
	"crypto/x509"
	"errors"
	"math/big"
	"sync"
	"time"

	"github.com/aavishield/admin-api/internal/models"
	"github.com/google/uuid"
	"gorm.io/gorm"
)

// CRLValidity is how long a published CRL stays current. Windows caches it
// until then, so one fetch per CA per week covers every leaf.
const CRLValidity = 7 * 24 * time.Hour

// LoadOrgCA returns the org's CA if it has one, without creating one — the
// CRL route is public, and must never make a CA for an arbitrary org id.
func LoadOrgCA(db *gorm.DB, orgID uuid.UUID) (*CA, error) {
	var row models.OrgCACert
	if err := db.Where("org_id = ?", orgID).First(&row).Error; err != nil {
		return nil, err
	}
	return loadCA(&row)
}

// RevocationList is the CA's signed CRL. It lists nothing: leaves live for
// days, and one that must stop working is stopped at the agent, which
// fetches a fresh leaf from this server. It exists so revocation checks have
// an answer.
func RevocationList(ca *CA) ([]byte, error) {
	if ca == nil || ca.Cert == nil || ca.Key == nil {
		return nil, errors.New("no CA")
	}
	now := time.Now()
	return x509.CreateRevocationList(rand.Reader, &x509.RevocationList{
		Number:     big.NewInt(now.Unix()),
		ThisUpdate: now.Add(-10 * time.Minute),
		NextUpdate: now.Add(CRLValidity),
	}, ca.Cert, ca.Key)
}

type cachedCRL struct {
	der []byte
	at  time.Time
}

var crlCache sync.Map // uuid.UUID -> cachedCRL

// OrgCRL is RevocationList for an org, signed at most once an hour.
func OrgCRL(db *gorm.DB, orgID uuid.UUID) ([]byte, error) {
	if v, ok := crlCache.Load(orgID); ok {
		if c := v.(cachedCRL); time.Since(c.at) < time.Hour {
			return c.der, nil
		}
	}
	ca, err := LoadOrgCA(db, orgID)
	if err != nil {
		return nil, err
	}
	der, err := RevocationList(ca)
	if err != nil {
		return nil, err
	}
	crlCache.Store(orgID, cachedCRL{der: der, at: time.Now()})
	return der, nil
}
