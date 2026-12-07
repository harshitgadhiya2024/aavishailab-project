package handlers

import "testing"

func TestRegistrableDomain(t *testing.T) {
	cases := map[string]string{
		"my.parallels.com":           "parallels.com",
		"parallels.com":              "parallels.com",
		"a.b.example.co.uk":          "example.co.uk",
		"files.company.com.au":       "company.com.au",
		"login.microsoftonline.com.": "microsoftonline.com",
		"localhost":                  "localhost",
	}
	for in, want := range cases {
		if got := registrableDomain(in); got != want {
			t.Errorf("registrableDomain(%q) = %q, want %q", in, got, want)
		}
	}
}

func TestDomainSuffixes(t *testing.T) {
	got := domainSuffixes("a.b.example.com")
	want := []string{"a.b.example.com", "b.example.com", "example.com"}
	if len(got) != len(want) {
		t.Fatalf("domainSuffixes = %v, want %v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("domainSuffixes = %v, want %v", got, want)
		}
	}
}
