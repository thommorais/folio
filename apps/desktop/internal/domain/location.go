package domain

import (
	"net/url"
	"strings"
)

type Location struct{ Client, Domain, Project, Section, Record string }

func ParseLocation(text string, origins ...string) (Location, bool) {
	text = strings.TrimSpace(text)
	u, err := url.Parse(text)
	if err != nil || u.User != nil {
		return Location{}, false
	}
	if u.IsAbs() || u.Host != "" {
		allowed := false
		for _, origin := range origins {
			base, err := url.Parse(origin)
			if err == nil && u.Scheme == base.Scheme && u.Host == base.Host {
				allowed = true
			}
		}
		if !allowed {
			return Location{}, false
		}
	} else if !strings.HasPrefix(text, "/") {
		return Location{}, false
	}
	parts := strings.Split(strings.Trim(u.Path, "/"), "/")
	if u.Path == "/" {
		return Location{}, true
	}
	if len(parts) >= 1 && (parts[0] == "knowledge" || parts[0] == "share") {
		if len(parts) > 2 || (parts[0] == "share" && len(parts) != 2) {
			return Location{}, false
		}
		l := Location{Section: parts[0]}
		if len(parts) == 2 {
			l.Record = parts[1]
		}
		return l, true
	}
	if len(parts) < 1 || len(parts) > 5 {
		return Location{}, false
	}
	l := Location{Client: parts[0]}
	if len(parts) > 1 {
		l.Domain = parts[1]
	}
	if len(parts) > 2 {
		l.Project = parts[2]
	}
	if len(parts) > 3 {
		l.Section = parts[3]
		switch l.Section {
		case "tickets", "plans", "journal", "logs", "interview":
		default:
			return Location{}, false
		}
	}
	if len(parts) > 4 {
		l.Record = parts[4]
	}
	return l, true
}
