package handlers

import (
	"reflect"
	"testing"
)

func TestProcessNamesForCoversEveryPlatform(t *testing.T) {
	cases := map[string][]string{
		"/Applications/VLC.app":                 {"vlc", "vlc.exe"},
		"/Applications/VLC.app/":                {"vlc", "vlc.exe"},
		"/Applications/Microsoft Teams.app":     {"microsoft teams", "microsoft teams.exe"},
		"/usr/bin/vlc":                          {"vlc"},
		`C:\Program Files\VideoLAN\VLC\vlc.exe`: {"vlc.exe"},
		"":                                      nil,
	}
	for path, want := range cases {
		if got := processNamesFor(path); !reflect.DeepEqual(got, want) {
			t.Errorf("processNamesFor(%q) = %v, want %v", path, got, want)
		}
	}
}
