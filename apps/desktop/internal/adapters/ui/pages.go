package ui

import (
	"context"
	"fmt"
	"strings"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type route struct {
	client  string
	domain  string
	project string
	section string
	ticket  string
	plan    string
	entry   string
	note    string
	shared  string
}

func (r route) page(a *App) (fyne.CanvasObject, func()) {
	switch {
	case r.section == "share" && r.shared != "":
		return sharedPage(a, r), nil
	case r.project != "" && r.section == "interview" && r.ticket != "":
		return interviewPage(a, r)
	case r.section == "knowledge":
		return knowledgePage(a, r), nil
	case r.project != "" && (r.section == "plans" || r.section == "logs" || r.section == "journal"):
		if r.plan != "" || r.entry != "" {
			return recordDetailPage(a, r), nil
		}
		return recordsPage(a, r), nil
	case r.project != "" && r.section == sectionTickets && r.ticket != "":
		return ticketPage(a, r), nil
	case r.project != "" && r.section == sectionTickets:
		return ticketsPage(a, r), nil
	case r.project != "":
		return projectPage(a, r), nil
	case r.client != "" && r.domain != "":
		return domainPage(a, r), nil
	case r.client != "":
		return clientPage(a, r), nil
	}
	return clientsPage(a)
}

type directory struct {
	clients []domain.Client
	domains []domain.Domain
}

func loadDirectory(a *App) (directory, error) {
	ctx := context.Background()
	var dir directory
	err := parallel(
		func() (err error) { dir.clients, err = a.deps.Directory.Clients(ctx); return },
		func() (err error) { dir.domains, err = a.deps.Directory.Domains(ctx); return },
	)
	if err != nil {
		return directory{}, err
	}
	return dir, nil
}

func (d directory) client(slug string) (domain.Client, bool) {
	for _, c := range d.clients {
		if c.Slug == slug {
			return c, true
		}
	}
	return domain.Client{}, false
}

func (d directory) domainsOf(client domain.Client) []domain.Domain {
	var out []domain.Domain
	for _, dom := range d.domains {
		if dom.ClientID == client.ID {
			out = append(out, dom)
		}
	}
	return out
}

func describe(descr string) string {
	if strings.TrimSpace(descr) == "" {
		return "No description."
	}
	return descr
}

func failure(a *App, r route, err error) fyne.CanvasObject {
	if a.handle(err) {
		return container.NewStack()
	}
	return kit.NewLoadError(err.Error(), func() { a.navigate(r) })
}

func pageTitle(title, descr string) fyne.CanvasObject {
	heading := kit.NewText(title, kit.TextHeading)
	heading.TextSize = 30
	if descr == "" {
		return heading
	}
	return kit.Column(kit.SpaceXSmall, heading, kit.NewParagraph(descr, kit.ColorDim))
}

func gone(title, back string, onBack func()) fyne.CanvasObject {
	name := kit.NewText(title, kit.TextBody)
	link := kit.NewLink(back, kit.TextBody, onBack)
	link.Color = theme.ColorNameForeground
	link.Underline = true
	return kit.Inset(kit.Symmetric(kit.SpaceXLarge, 0), kit.Column(12,
		kit.Row(0, name, kit.NewText(" was deleted.", kit.TextDim)),
		kit.Row(0, link),
	))
}

func crumbs(a *App, items ...kit.Crumb) fyne.CanvasObject {
	root := kit.Crumb{Icon: kit.IconHouse, Label: "Clients", OnTapped: func() { a.navigate(route{}) }}
	all := append([]kit.Crumb{root}, items...)
	names := make([]string, len(all))
	for index, c := range all {
		names[index] = c.Label
	}
	shown := []kit.Crumb{}
	for _, index := range domain.BreadcrumbIndices(names) {
		shown = append(shown, all[index])
	}
	return kit.NewBreadcrumbs(shown...)
}

func greetingLine(name string) fyne.CanvasObject {
	hello := kit.NewText(greeting(time.Now()), kit.TextHeading)
	hello.TextSize = 38
	parts := []fyne.CanvasObject{hello}
	if first := firstName(name); first != "" {
		comma := kit.NewText(", ", kit.TextHeading)
		comma.TextSize = 38
		who := kit.NewText(first, kit.TextHeading)
		who.TextSize, who.Color = 38, kit.ColorDim
		parts = append(parts, comma, who)
	}
	return container.NewCenter(kit.Row(0, parts...))
}

func clientsPage(a *App) (fyne.CanvasObject, func()) {
	header := kit.Column(0, greetingLine(a.session.Name))
	body := kit.Column(kit.SpaceXLarge, kit.Inset(kit.Insets{Top: kit.SpaceLarge, Bottom: kit.SpaceMedium}, header))
	var tick *ticker

	visit := a.visit
	async(a, func() (directory, error) { return loadDirectory(a) }, func(dir directory, err error) {
		if !a.current(visit) {
			return
		}
		if err != nil {
			body.Add(failure(a, route{}, err))
			return
		}

		tick = newTicker(buildInsights(dir.clients, dir.domains), func(i insight) {
			a.navigate(route{client: i.client, domain: i.domain})
		})
		header.Add(container.NewCenter(kit.Fixed(512, 0, tick)))
		tick.Start()

		if len(dir.clients) == 0 {
			body.Add(kit.NewText("No clients yet.", kit.TextDim))
			return
		}
		cards := kit.Grid(2, kit.SpaceMedium)
		for _, c := range dir.clients {
			count := len(dir.domainsOf(c))
			meta := fmt.Sprintf("%s · %s", c.Slug, plural(count, "domain", "domains"))
			cards.Add(kit.NewInfoCard(c.Name, describe(c.Descr), meta, nil, func() {
				a.navigate(route{client: c.Slug})
			}))
		}
		body.Add(cards)
	})

	return body, func() {
		if tick != nil {
			tick.Stop()
		}
	}
}

func clientPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(kit.SpaceLarge, crumbs(a, kit.Crumb{Label: r.client}))

	visit := a.visit
	async(a, func() (directory, error) { return loadDirectory(a) }, func(dir directory, err error) {
		if !a.current(visit) {
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		client, ok := dir.client(r.client)
		if !ok {
			body.Add(gone(r.client, "Back to clients", func() { a.navigate(route{}) }))
			return
		}

		domains := dir.domainsOf(client)
		if len(domains) == 1 {
			a.navigate(route{client: r.client, domain: domains[0].Slug})
			return
		}

		body.Objects[0] = crumbs(a, kit.Crumb{Label: client.Name})
		body.Add(pageTitle(client.Name, client.Descr))
		if len(domains) == 0 {
			body.Add(kit.NewText("No domains in this client yet.", kit.TextDim))
			body.Refresh()
			return
		}
		cards := kit.Grid(2, kit.SpaceMedium)
		for _, d := range domains {
			meta := fmt.Sprintf("%s · %s", d.Slug, plural(len(d.Members), "member", "members"))
			cards.Add(kit.NewInfoCard(d.Name, describe(d.Descr), meta, nil, func() {
				a.navigate(route{client: r.client, domain: d.Slug})
			}))
		}
		body.Add(cards)
	})

	return body
}

type domainView struct {
	client   domain.Client
	domain   domain.Domain
	found    bool
	projects []domain.Project
}

func domainPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(kit.SpaceLarge, crumbs(a, kit.Crumb{Label: r.client}, kit.Crumb{Label: r.domain}))

	visit := a.visit
	async(a, func() (domainView, error) {
		dir, err := loadDirectory(a)
		if err != nil {
			return domainView{}, err
		}
		client, _ := dir.client(r.client)
		for _, d := range dir.domainsOf(client) {
			if d.Slug == r.domain {
				projects, err := a.deps.Projects.InDomain(context.Background(), d.ID)
				return domainView{client: client, domain: d, found: true, projects: projects}, err
			}
		}
		return domainView{client: client}, nil
	}, func(view domainView, err error) {
		if !a.current(visit) {
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		if !view.found {
			body.Add(gone(r.domain, "Back to "+r.client, func() { a.navigate(route{client: r.client}) }))
			return
		}
		if len(view.projects) == 1 {
			a.navigate(route{client: r.client, domain: r.domain, project: view.projects[0].Slug})
			return
		}

		body.Objects[0] = crumbs(a,
			kit.Crumb{Label: view.client.Name, OnTapped: func() { a.navigate(route{client: r.client}) }},
			kit.Crumb{Label: view.domain.Name},
		)
		body.Add(pageTitle(view.domain.Name, view.domain.Descr))
		body.Add(roster(view.domain.Members))

		if len(view.projects) == 0 {
			body.Add(kit.NewEmptyState("No projects in this domain yet.",
				fmt.Sprintf(`folio project create "<name>" --domain %s/%s`, r.client, r.domain)))
			body.Refresh()
			return
		}
		cards := kit.Grid(2, kit.SpaceMedium)
		for _, p := range view.projects {
			var badge fyne.CanvasObject
			if p.Archived {
				badge = kit.NewBadge("Archived", kit.BadgeMuted)
			}
			cards.Add(kit.NewInfoCard(p.Name, describe(p.Descr), p.Slug, badge, func() {
				a.navigate(route{client: r.client, domain: r.domain, project: p.Slug})
			}))
		}
		body.Add(cards)
	})

	return body
}

var roleBadge = map[domain.Role]kit.BadgeVariant{
	domain.RoleOwner:  kit.BadgeActive,
	domain.RoleEditor: kit.BadgeNeutral,
	domain.RoleViewer: kit.BadgeMuted,
}

func roster(members []domain.Member) fyne.CanvasObject {
	if len(members) == 0 {
		return kit.NewText("No members yet.", kit.TextDim)
	}
	badges := kit.Wrap(kit.SpaceSmall)
	for _, m := range orderMembers(members) {
		b := kit.NewBadge(memberLabel(m), roleBadge[m.Role])
		b.Detail = string(m.Role)
		badges.Add(b)
	}
	return kit.Column(kit.SpaceSmall, kit.NewText("MEMBERS", kit.TextSmall), badges)
}
