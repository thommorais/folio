package kit

import (
	"testing"
	"time"
)

func TestRelativeTime(t *testing.T) {
	now := time.Date(2026, 10, 21, 12, 0, 0, 0, time.UTC)
	cases := []struct {
		at   time.Time
		want string
	}{
		{time.Time{}, ""},
		{now.Add(-20 * time.Second), "just now"},
		{now.Add(time.Minute), "just now"},
		{now.Add(-1 * time.Minute), "1 minute ago"},
		{now.Add(-5 * time.Minute), "5 minutes ago"},
		{now.Add(-1 * time.Hour), "1 hour ago"},
		{now.Add(-23 * time.Hour), "23 hours ago"},
		{now.Add(-24 * time.Hour), "1 day ago"},
		{now.Add(-3 * 24 * time.Hour), "3 days ago"},
		{now.Add(-7 * 24 * time.Hour), "1 week ago"},
		{now.Add(-20 * 24 * time.Hour), "2 weeks ago"},
		{now.Add(-31 * 24 * time.Hour), "1 month ago"},
		{now.Add(-300 * 24 * time.Hour), "10 months ago"},
		{now.Add(-365 * 24 * time.Hour), "1 year ago"},
		{now.Add(-800 * 24 * time.Hour), "2 years ago"},
	}
	for _, tc := range cases {
		if got := RelativeTime(tc.at, now); got != tc.want {
			t.Errorf("RelativeTime(%v) = %q, want %q", now.Sub(tc.at), got, tc.want)
		}
	}
}

func TestInitials(t *testing.T) {
	cases := map[[2]string]string{
		{"Ada Lovelace", "ada@x.io"}: "AL",
		{"ada", "ada@x.io"}:          "A",
		{"", "grace@x.io"}:           "G",
		{"  ", ""}:                   "",
		{"Jean Luc Picard", ""}:      "JP",
	}
	for in, want := range cases {
		if got := Initials(in[0], in[1]); got != want {
			t.Errorf("Initials(%q, %q) = %q, want %q", in[0], in[1], got, want)
		}
	}
}
