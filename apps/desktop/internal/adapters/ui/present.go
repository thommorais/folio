package ui

import (
	"fmt"
	"sort"
	"strings"
	"time"

	"folio/desktop/internal/domain"
)

func greeting(now time.Time) string {
	hour := now.Hour()
	switch {
	case hour >= 5 && hour < 12:
		return "Good morning"
	case hour >= 12 && hour < 17:
		return "Good afternoon"
	}
	return "Good evening"
}

func firstName(name string) string {
	fields := strings.Fields(name)
	if len(fields) == 0 {
		return ""
	}
	return fields[0]
}

func plural(n int, one, many string) string {
	if n == 1 {
		return fmt.Sprintf("%d %s", n, one)
	}
	return fmt.Sprintf("%d %s", n, many)
}

type insight struct {
	key    string
	before string
	link   string
	after  string
	client string
	domain string
}

func buildInsights(clients []domain.Client, domains []domain.Domain) []insight {
	var out []insight
	if len(clients) > 0 {
		out = append(out, insight{key: "clients", before: "You work across ", link: plural(len(clients), "client", "clients"), after: "."})
	}
	if len(domains) > 0 {
		out = append(out, insight{key: "domains", before: "Spanning ", link: plural(len(domains), "domain", "domains"), after: "."})
	}

	if recent, ok := mostRecent(domains); ok {
		for _, c := range clients {
			if c.ID == recent.ClientID {
				out = append(out, insight{key: "recent", before: "Last touched: ", link: recent.Name, after: ".", client: c.Slug, domain: recent.Slug})
				break
			}
		}
	}

	shared := 0
	for _, d := range domains {
		if len(d.Members) > 1 {
			shared++
		}
	}
	if shared > 0 {
		out = append(out, insight{key: "shared", link: plural(shared, "domain", "domains"), after: " you share with someone else."})
	}

	if len(out) == 0 {
		out = append(out, insight{key: "empty", after: "No clients yet. Create one to get started."})
	}
	return out
}

func mostRecent(domains []domain.Domain) (domain.Domain, bool) {
	if len(domains) == 0 {
		return domain.Domain{}, false
	}
	recent := domains[0]
	for _, d := range domains[1:] {
		if d.UpdatedAt.After(recent.UpdatedAt) {
			recent = d
		}
	}
	return recent, true
}

var roleRank = map[domain.Role]int{domain.RoleOwner: 0, domain.RoleEditor: 1, domain.RoleViewer: 2}

func memberLabel(m domain.Member) string {
	if name := strings.TrimSpace(m.Name); name != "" {
		return name
	}
	if m.Email != "" {
		return m.Email
	}
	return "Unknown"
}

func orderMembers(members []domain.Member) []domain.Member {
	out := append([]domain.Member(nil), members...)
	sort.SliceStable(out, func(i, j int) bool {
		if roleRank[out[i].Role] != roleRank[out[j].Role] {
			return roleRank[out[i].Role] < roleRank[out[j].Role]
		}
		return strings.ToLower(memberLabel(out[i])) < strings.ToLower(memberLabel(out[j]))
	})
	return out
}
