package handlers

import (
	"testing"

	"github.com/aavishield/admin-api/internal/models"
)

func TestHostBlockedMatchesLikeTheAgent(t *testing.T) {
	blocked := blockedDomains([]models.DomainRule{
		{Domain: "reddit.com", Action: "block"},
		{Domain: "*.quora.com", Action: "block"},
		{Domain: "cnn.com", Action: "alert"},
		{Domain: "com", Action: "block"},
	})
	cases := map[string]bool{
		"reddit.com":     true,
		"www.reddit.com": true,
		"old.reddit.com": true,
		"REDDIT.com.":    true,
		"quora.com":      true,
		"es.quora.com":   true,
		"notreddit.com":  false,
		"cnn.com":        false, // alert only: still allowed, nothing to request
		"example.com":    false, // a rule on a bare TLD never matches
		"httpbin.org":    false, // its policy was deleted
		"":               false,
	}
	for host, want := range cases {
		if got := hostBlocked(blocked, host); got != want {
			t.Errorf("hostBlocked(%q) = %v, want %v", host, got, want)
		}
	}
}
