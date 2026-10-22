package domain

import (
	"sort"
	"strings"
)

type Place struct{ Kind, Title, Context, Client, Domain, Project string }

func MatchPlaces(term string, clients []Client, domains []Domain, projects []Project) []Place {
	term = strings.ToLower(strings.TrimSpace(term))
	if term == "" {
		return nil
	}
	clientByID := map[string]Client{}
	for _, c := range clients {
		clientByID[c.ID] = c
	}
	domainByID := map[string]Domain{}
	for _, d := range domains {
		domainByID[d.ID] = d
	}
	type candidate struct {
		place Place
		rank  int
	}
	rank := func(name, slug string) int {
		for _, s := range []string{name, slug} {
			if strings.HasPrefix(strings.ToLower(s), term) {
				return 0
			}
		}
		for _, s := range []string{name, slug} {
			if strings.Contains(strings.ToLower(s), term) {
				return 1
			}
		}
		return -1
	}
	groups := [][]candidate{{}, {}}
	for _, d := range domains {
		c, ok := clientByID[d.ClientID]
		r := rank(d.Name, d.Slug)
		if ok && r >= 0 {
			groups[0] = append(groups[0], candidate{Place{Kind: "domain", Title: d.Name, Context: c.Name, Client: c.Slug, Domain: d.Slug}, r})
		}
	}
	for _, p := range projects {
		d, ok := domainByID[p.DomainID]
		c, found := clientByID[d.ClientID]
		r := rank(p.Name, p.Slug)
		if ok && found && r >= 0 {
			groups[1] = append(groups[1], candidate{Place{Kind: "project", Title: p.Name, Context: c.Name + " / " + d.Name, Client: c.Slug, Domain: d.Slug, Project: p.Slug}, r})
		}
	}
	out := []Place{}
	for _, group := range groups {
		sort.SliceStable(group, func(i, j int) bool { return group[i].rank < group[j].rank })
		for _, c := range group {
			out = append(out, c.place)
		}
	}
	if len(out) > 8 {
		out = out[:8]
	}
	return out
}
