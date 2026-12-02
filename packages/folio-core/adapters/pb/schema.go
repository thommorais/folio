package pb

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"slices"
	"sort"
	"strings"

	"ganigeorgiev.com/pocketbase/dbx"
	"ganigeorgiev.com/pocketbase/pocketbase/core"
	"ganigeorgiev.com/pocketbase/pocketbase/tools/types"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

const me = "@request.auth.id"

type reach int

const (
	toRead reach = iota
	toWrite
	toAdmin
)

func reachProject(prefix string, level reach) string {
	grants := prefix + "journ_project_grants_via_project"
	owners := prefix + "domain.client.journ_client_members_via_client"
	role := ""
	switch level {
	case toWrite:
		role = " && " + grants + ".role ?!= 'viewer'"
	case toAdmin:
		role = " && " + grants + ".role ?= 'owner'"
	}
	return "((" + owners + ".user ?= " + me + " && " + owners + ".role ?= 'owner')" +
		" || (" + grants + ".user ?= " + me + role + ")" +
		" || (" + grants + ".domain.journ_members_via_domain.user ?= " + me + role + "))"
}

func ownerOfClient(prefix string) string {
	owners := prefix + "journ_client_members_via_client"
	return "(" + owners + ".user ?= " + me + " && " + owners + ".role ?= 'owner')"
}

func domainVisible(prefix string) string {
	return "(" + prefix + "journ_members_via_domain.user ?= " + me +
		" || " + ownerOfClient(prefix+"client.") +
		" || " + prefix + "journ_projects_via_domain.journ_project_grants_via_project.user ?= " + me + ")"
}

func strPtr(s string) *string { return &s }

func autodates() []core.Field {
	return []core.Field{
		&core.AutodateField{Name: "created", OnCreate: true},
		&core.AutodateField{Name: "updated", OnCreate: true, OnUpdate: true},
	}
}

func ensureClients(app core.App) error {
	if _, ok := find(app, ColClients); ok {
		return nil
	}
	c := core.NewBaseCollection(ColClients)
	c.Fields.Add(
		&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`, Presentable: true},
		&core.TextField{Name: "name", Required: true, Max: rules.NameMaxLen, Presentable: true},
		&core.TextField{Name: "site", Max: 300},
		&core.TextField{Name: "logo", Max: 300},
		&core.TextField{Name: "descr", Max: rules.DescrMaxLen},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_clients_slug", true, "slug", "")

	return app.Save(c)
}

func ensureDomains(app core.App) error {
	if _, ok := find(app, ColDomains); ok {
		return nil
	}
	clients, err := app.FindCollectionByNameOrId(ColClients)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColDomains)
	c.Fields.Add(
		&core.RelationField{Name: "client", Required: true, CollectionId: clients.Id, CascadeDelete: true, MaxSelect: 1},
		&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`, Presentable: true},
		&core.TextField{Name: "name", Required: true, Max: rules.NameMaxLen, Presentable: true},
		&core.TextField{Name: "descr", Max: rules.DescrMaxLen},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_domains_slug", true, "client, slug", "")
	c.AddIndex("idx_journ_domains_client", false, "client", "")

	return app.Save(c)
}

func ensureProjects(app core.App) error {
	if _, ok := find(app, ColProjects); ok {
		return nil
	}
	c := core.NewBaseCollection(ColProjects)
	c.Fields.Add(
		&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`, Presentable: true},
		&core.TextField{Name: "name", Required: true, Max: rules.NameMaxLen, Presentable: true},
		&core.TextField{Name: "descr", Max: rules.DescrMaxLen},
		&core.BoolField{Name: "archived"},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_projects_slug", true, "slug", "")

	return app.Save(c)
}

func ensureMembers(app core.App) error {
	if _, ok := find(app, ColMembers); ok {
		return nil
	}
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColMembers)
	c.Fields.Add(
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "user", Required: true, CollectionId: users.Id, CascadeDelete: true, MaxSelect: 1},
		&core.SelectField{Name: "role", Required: true, MaxSelect: 1, Values: []string{"owner", "editor", "viewer"}},
	)
	c.Fields.Add(autodates()...)
	// One row per user per project: the unique index is what stops a
	// duplicate membership from producing two conflicting roles.
	c.AddIndex("idx_journ_members_unique", true, "project, user", "")
	c.AddIndex("idx_journ_members_user", false, "user", "")

	return app.Save(c)
}

func ensurePlans(app core.App) error {
	if _, ok := find(app, ColPlans); ok {
		return nil
	}
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColPlans)
	c.Fields.Add(
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.TextField{Name: "title", Required: true, Max: rules.TitleMaxLen, Presentable: true},
		&core.TextField{Name: "goal", Max: rules.DescrMaxLen},
		&core.SelectField{Name: "status", Required: true, MaxSelect: 1, Values: []string{"draft", "active", "done", "abandoned"}},
		&core.JSONField{Name: "tags", MaxSize: 4000},
		&core.RelationField{Name: "created_by", CollectionId: users.Id, MaxSelect: 1},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_plans_project", false, "project", "")

	return app.Save(c)
}

// ensurePlanIssue adds the relation back to issues. It cannot live in
// ensurePlans: issues carry a plan relation of their own, so plans are created
// first and this closes the cycle once both collections exist.
func ensurePlanIssue(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColPlans)
	if err != nil {
		return err
	}
	if c.Fields.GetByName("issue") != nil {
		return nil
	}
	issues, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}

	// Deleting an issue detaches its plans rather than destroying them.
	c.Fields.Add(&core.RelationField{Name: "issue", CollectionId: issues.Id, CascadeDelete: false, MaxSelect: 1})
	c.AddIndex("idx_journ_plans_issue", false, "issue", "")

	return app.Save(c)
}

var wayfinderValues = []string{"map", "research", "prototype", "grilling", "task"}

func ensureIssues(app core.App) error {
	if _, ok := find(app, ColIssues); ok {
		return nil
	}
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	domains, err := app.FindCollectionByNameOrId(ColDomains)
	if err != nil {
		return err
	}
	plans, err := app.FindCollectionByNameOrId(ColPlans)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColIssues)
	c.Fields.Add(
		&core.RelationField{Name: "domain", Required: true, CollectionId: domains.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.SelectField{Name: "kind", Required: true, MaxSelect: 1, Values: []string{"ticket"}},
		&core.RelationField{Name: "plan", CollectionId: plans.Id, CascadeDelete: false, MaxSelect: 1},
		&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`},
		&core.TextField{Name: "title", Required: true, Max: rules.TitleMaxLen, Presentable: true},
		&core.EditorField{Name: "body", MaxSize: rules.BodyMaxLen},
		&core.SelectField{Name: "status", Required: true, MaxSelect: 1, Values: issueStatuses},
		&core.SelectField{Name: "priority", Required: true, MaxSelect: 1, Values: []string{"low", "medium", "high"}},
		&core.NumberField{Name: "size", OnlyInt: true},
		&core.RelationField{Name: "assignee", CollectionId: users.Id, CascadeDelete: false, MaxSelect: 1},
		&core.JSONField{Name: "tags", MaxSize: 4000},
		&core.NumberField{Name: "position", OnlyInt: true},
		&core.DateField{Name: "due_date"},
		&core.SelectField{Name: "wayfinder", MaxSelect: 1, Values: wayfinderValues},
		&core.TextField{Name: "external_ref", Max: rules.RefMaxLen},
		&core.RelationField{Name: "created_by", CollectionId: users.Id, MaxSelect: 1},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_issues_slug", true, "project, slug", "")
	c.AddIndex("idx_journ_issues_status", false, "project, kind, status", "")
	c.AddIndex("idx_journ_issues_plan", false, "plan", "")
	c.AddIndex("idx_journ_issues_assignee", false, "assignee", "")
	c.AddIndex("idx_journ_issues_domain", false, "domain", "")

	return app.Save(c)
}

var issueStatuses = []string{"open", "in_progress", "blocked", "pending", "done", "cancelled"}

func ensureIssueLinks(app core.App) error {
	if _, ok := find(app, ColLinks); ok {
		return nil
	}
	domains, err := app.FindCollectionByNameOrId(ColDomains)
	if err != nil {
		return err
	}
	issues, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColLinks)
	c.Fields.Add(
		&core.RelationField{Name: "domain", Required: true, CollectionId: domains.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "from", Required: true, CollectionId: issues.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "to", Required: true, CollectionId: issues.Id, CascadeDelete: true, MaxSelect: 1},
		&core.SelectField{Name: "kind", Required: true, MaxSelect: 1, Values: []string{"blocks", "relates", "parent"}},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_links_unique", true, "[[from]], [[to]], kind", "")
	c.AddIndex("idx_journ_links_to", false, "[[to]], kind", "")

	return app.Save(c)
}

func ensureEntries(app core.App) error {
	if _, ok := find(app, ColEntries); ok {
		return nil
	}
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	domains, err := app.FindCollectionByNameOrId(ColDomains)
	if err != nil {
		return err
	}
	issues, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	plans, err := app.FindCollectionByNameOrId(ColPlans)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColEntries)
	c.Fields.Add(
		&core.RelationField{Name: "domain", Required: true, CollectionId: domains.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.SelectField{Name: "kind", Required: true, MaxSelect: 1, Values: entryKinds},
		&core.RelationField{Name: "issue", CollectionId: issues.Id, CascadeDelete: false, MaxSelect: 1},
		&core.RelationField{Name: "plan", CollectionId: plans.Id, CascadeDelete: false, MaxSelect: 1},
		&core.TextField{Name: "slug", Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`},
		&core.TextField{Name: "title", Max: rules.TitleMaxLen, Presentable: true},
		&core.EditorField{Name: "body", MaxSize: rules.BodyMaxLen},
		&core.TextField{Name: "branch", Max: rules.RefMaxLen},
		&core.TextField{Name: "pr", Max: rules.RefMaxLen},
		&core.TextField{Name: "external_ref", Max: rules.RefMaxLen},
		&core.JSONField{Name: "meta", MaxSize: 100000},
		&core.JSONField{Name: "tags", MaxSize: 4000},
		&core.RelationField{Name: "created_by", CollectionId: users.Id, MaxSelect: 1},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_entries_slug", true, "project, slug", "slug != ''")
	c.AddIndex("idx_journ_entries_kind", false, "project, kind, created", "")
	c.AddIndex("idx_journ_entries_issue", false, "issue", "")
	c.AddIndex("idx_journ_entries_plan", false, "plan", "")
	c.AddIndex("idx_journ_entries_branch", false, "branch", "")
	c.AddIndex("idx_journ_entries_external_ref", false, "external_ref", "")

	return app.Save(c)
}

var entryKinds = []string{"journal", "doc", "log", "resolution", "handoff"}

func migrateTodosToTickets(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	field, ok := c.Fields.GetByName("kind").(*core.SelectField)
	if !ok {
		return fmt.Errorf("%s.kind is not a select field", ColIssues)
	}
	if _, err := app.DB().NewQuery(`UPDATE ` + ColIssues + ` SET kind = 'ticket' WHERE kind = 'todo'`).Execute(); err != nil {
		return fmt.Errorf("retag todos: %w", err)
	}
	if slices.Equal(field.Values, []string{"ticket"}) {
		return nil
	}
	field.Values = []string{"ticket"}
	return app.Save(c)
}

func ensureEntryKinds(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColEntries)
	if err != nil {
		return err
	}
	field, ok := c.Fields.GetByName("kind").(*core.SelectField)
	if !ok {
		return fmt.Errorf("%s.kind is not a select field", ColEntries)
	}
	missing := false
	for _, kind := range entryKinds {
		if !slices.Contains(field.Values, kind) {
			field.Values = append(field.Values, kind)
			missing = true
		}
	}
	if !missing {
		return nil
	}
	return app.Save(c)
}

func knowledgeFields() []core.Field {
	return []core.Field{
		&core.TextField{Name: "symptom", Max: rules.DescrMaxLen},
		&core.JSONField{Name: "errors", MaxSize: rules.KnowledgeErrorsMax*rules.KnowledgeErrorMaxLen + 4000},
		&core.EditorField{Name: "cause", MaxSize: rules.BodyMaxLen},
		&core.EditorField{Name: "fix", MaxSize: rules.BodyMaxLen},
		&core.EditorField{Name: "verification", MaxSize: rules.BodyMaxLen},
		&core.TextField{Name: "source", Max: rules.RefMaxLen},
	}
}

func ensureKnowledgeFields(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColKnowledge)
	if err != nil {
		return err
	}
	missing := false
	for _, field := range knowledgeFields() {
		if c.Fields.GetByName(field.GetName()) == nil {
			c.Fields.Add(field)
			missing = true
		}
	}
	if !missing {
		return nil
	}
	return app.Save(c)
}

func ensureProjectSlugScope(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	for _, idx := range c.Indexes {
		if strings.Contains(idx, "idx_journ_projects_slug") && strings.Contains(idx, "domain") {
			return nil
		}
	}
	c.RemoveIndex("idx_journ_projects_slug")
	c.AddIndex("idx_journ_projects_slug", true, "domain, slug", "")
	return app.Save(c)
}

func numberDuplicateProjectNames(app core.App) error {
	records, err := app.FindAllRecords(ColProjects)
	if err != nil {
		return err
	}
	sort.SliceStable(records, func(i, j int) bool {
		a, b := records[i].GetDateTime("created").Time(), records[j].GetDateTime("created").Time()
		if !a.Equal(b) {
			return a.Before(b)
		}
		return records[i].Id < records[j].Id
	})

	byDomain := map[string][]string{}
	for _, rec := range records {
		domainID := rec.GetString("domain")
		name := rules.NumberedName(rec.GetString("name"), byDomain[domainID])
		if name != rec.GetString("name") {
			rec.Set("name", name)
			if err := app.Save(rec); err != nil {
				return err
			}
		}
		byDomain[domainID] = append(byDomain[domainID], name)
	}
	return nil
}

func ensureProjectNameScope(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	for _, idx := range c.Indexes {
		if strings.Contains(idx, "idx_journ_projects_name") {
			return nil
		}
	}
	if err := numberDuplicateProjectNames(app); err != nil {
		return err
	}
	c, err = app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	c.AddIndex("idx_journ_projects_name", true, "domain, lower(trim(name))", "")
	return app.Save(c)
}

const DefaultProjectsParam = "folio_default_projects"

func ensureDefaultProjects(app core.App) error {
	marker := &core.Param{}
	err := app.ModelQuery(marker).Model(DefaultProjectsParam, marker)
	if err == nil {
		return nil
	}
	if !errors.Is(err, sql.ErrNoRows) {
		return err
	}

	domains, err := app.FindAllRecords(ColDomains)
	if err != nil {
		return err
	}
	repo := NewProjectRepository(app)
	for _, d := range domains {
		if existing, err := app.FindFirstRecordByData(ColProjects, "domain", d.Id); err == nil && existing != nil {
			continue
		}
		_, err := repo.Create(context.Background(), domain.Project{
			ID: domain.ProjectID(core.GenerateDefaultRandomId()), DomainID: domain.DomainID(d.Id), Slug: "default", Name: "default",
		})
		if err != nil {
			return fmt.Errorf("default project for domain %s: %w", d.Id, err)
		}
	}

	marker = &core.Param{}
	marker.Id = DefaultProjectsParam
	marker.Value = types.JSONRaw("true")
	marker.MarkAsNew()
	return app.Save(marker)
}

func ensureIssueStatuses(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	field, ok := c.Fields.GetByName("status").(*core.SelectField)
	if !ok {
		return fmt.Errorf("%s.status is not a select field", ColIssues)
	}
	missing := false
	for _, status := range issueStatuses {
		if !slices.Contains(field.Values, status) {
			field.Values = append(field.Values, status)
			missing = true
		}
	}
	if !missing {
		return nil
	}
	return app.Save(c)
}

func ensureIssueResolution(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	if c.Fields.GetByName("resolution_entry") != nil {
		return nil
	}
	entries, err := app.FindCollectionByNameOrId(ColEntries)
	if err != nil {
		return err
	}

	if c.Fields.GetByName("resolution") == nil {
		c.Fields.Add(&core.TextField{Name: "resolution", Max: rules.TitleMaxLen})
	}
	c.Fields.Add(&core.RelationField{Name: "resolution_entry", CollectionId: entries.Id, CascadeDelete: false, MaxSelect: 1})

	return app.Save(c)
}

func ensureIssueParent(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	if c.Fields.GetByName("parent") != nil {
		return nil
	}

	c.Fields.Add(&core.RelationField{Name: "parent", CollectionId: c.Id, CascadeDelete: false, MaxSelect: 1})
	c.AddIndex("idx_journ_issues_parent", false, "parent", "")

	return app.Save(c)
}

// moveParentLinks copies each parent link onto its child and deletes the link
// row, so the field is the one place a parent is stored. Safe to run again: a
// second pass finds no parent rows.
func moveParentLinks(app core.App) error {
	rows, err := app.FindAllRecords(ColLinks, dbx.HashExp{"kind": "parent"})
	if err != nil {
		return err
	}
	sort.SliceStable(rows, func(a, b int) bool {
		return rows[a].GetDateTime("created").Time().Before(rows[b].GetDateTime("created").Time())
	})

	for _, row := range rows {
		child, err := app.FindRecordById(ColIssues, row.GetString("from"))
		if err == nil {
			if _, perr := app.FindRecordById(ColIssues, row.GetString("to")); perr == nil {
				child.Set("parent", row.GetString("to"))
				if err := app.Save(child); err != nil {
					return fmt.Errorf("move parent of %s: %w", child.Id, err)
				}
			}
		}
		if err := app.Delete(row); err != nil {
			return fmt.Errorf("drop parent link %s: %w", row.Id, err)
		}
	}
	return nil
}

func ensureIssueNote(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	missingNote := c.Fields.GetByName("note") == nil
	missingAt := c.Fields.GetByName("note_at") == nil
	if !missingNote && !missingAt {
		return nil
	}
	if missingNote {
		c.Fields.Add(&core.TextField{Name: "note", Max: rules.TitleMaxLen})
	}
	if missingAt {
		c.Fields.Add(&core.DateField{Name: "note_at"})
	}

	return app.Save(c)
}

func ensureIssueArchived(app core.App) error {
	c, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	if c.Fields.GetByName("archived") != nil {
		return nil
	}
	c.Fields.Add(&core.BoolField{Name: "archived"})

	return app.Save(c)
}

func ensureInterviews(app core.App) error {
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	issues, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	interviews, ok := find(app, ColInterviews)
	if !ok {
		c := core.NewBaseCollection(ColInterviews)
		c.Fields.Add(
			&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
			&core.RelationField{Name: "issue", Required: true, CollectionId: issues.Id, CascadeDelete: true, MaxSelect: 1},
			&core.TextField{Name: "topic", Required: true, Max: rules.TitleMaxLen},
			&core.JSONField{Name: "state", MaxSize: interviewStateMaxBytes},
			&core.SelectField{Name: "agent_status", Required: true, MaxSelect: 1, Values: []string{"waiting", "working"}},
			&core.DateField{Name: "agent_since"},
			&core.NumberField{Name: "handled", OnlyInt: true},
			&core.DateField{Name: "finished_at"},
			&core.RelationField{Name: "created_by", CollectionId: users.Id, MaxSelect: 1},
		)
		c.Fields.Add(autodates()...)
		c.AddIndex("idx_journ_interviews_issue", false, "issue", "")
		if err := app.Save(c); err != nil {
			return err
		}
		interviews = c
	}

	if _, ok := find(app, ColInterviewEvents); ok {
		return nil
	}
	c := core.NewBaseCollection(ColInterviewEvents)
	c.Fields.Add(
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "interview", Required: true, CollectionId: interviews.Id, CascadeDelete: true, MaxSelect: 1},
		&core.NumberField{Name: "seq", Required: true, OnlyInt: true},
		&core.DateField{Name: "at", Required: true},
		&core.JSONField{Name: "actions", MaxSize: interviewActionsMaxBytes},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_interview_events_seq", true, "interview, seq", "")
	return app.Save(c)
}

const (
	interviewStateMaxBytes   = 5 << 20
	interviewActionsMaxBytes = 1 << 20
)

func ensureTags(app core.App) error {
	if _, ok := find(app, ColTags); ok {
		return nil
	}
	domains, err := app.FindCollectionByNameOrId(ColDomains)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColTags)
	c.Fields.Add(
		&core.RelationField{Name: "domain", Required: true, CollectionId: domains.Id, CascadeDelete: true, MaxSelect: 1},
		&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`, Presentable: true},
		&core.TextField{Name: "name", Required: true, Max: 60, Presentable: true},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_tags_slug", true, "domain, slug", "")

	return app.Save(c)
}

func ensureTagJoins(app core.App) error {
	tags, err := app.FindCollectionByNameOrId(ColTags)
	if err != nil {
		return err
	}

	if _, ok := find(app, ColIssueTags); !ok {
		issues, err := app.FindCollectionByNameOrId(ColIssues)
		if err != nil {
			return err
		}
		c := core.NewBaseCollection(ColIssueTags)
		c.Fields.Add(
			&core.RelationField{Name: "issue", Required: true, CollectionId: issues.Id, CascadeDelete: true, MaxSelect: 1},
			&core.RelationField{Name: "tag", Required: true, CollectionId: tags.Id, CascadeDelete: true, MaxSelect: 1},
		)
		c.Fields.Add(autodates()...)
		c.AddIndex("idx_journ_issue_tags_unique", true, "issue, tag", "")
		c.AddIndex("idx_journ_issue_tags_tag", false, "tag", "")
		if err := app.Save(c); err != nil {
			return err
		}
	}

	if _, ok := find(app, ColEntryTags); !ok {
		entries, err := app.FindCollectionByNameOrId(ColEntries)
		if err != nil {
			return err
		}
		c := core.NewBaseCollection(ColEntryTags)
		c.Fields.Add(
			&core.RelationField{Name: "entry", Required: true, CollectionId: entries.Id, CascadeDelete: true, MaxSelect: 1},
			&core.RelationField{Name: "tag", Required: true, CollectionId: tags.Id, CascadeDelete: true, MaxSelect: 1},
		)
		c.Fields.Add(autodates()...)
		c.AddIndex("idx_journ_entry_tags_unique", true, "entry, tag", "")
		c.AddIndex("idx_journ_entry_tags_tag", false, "tag", "")
		if err := app.Save(c); err != nil {
			return err
		}
	}

	return nil
}

func ensureShares(app core.App) error {
	if _, ok := find(app, ColShares); ok {
		return nil
	}
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	issues, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	plans, err := app.FindCollectionByNameOrId(ColPlans)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColShares)
	c.Fields.Add(
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "issue", CollectionId: issues.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "plan", CollectionId: plans.Id, CascadeDelete: true, MaxSelect: 1},
		&core.TextField{Name: "label", Required: true, Max: rules.NameMaxLen, Presentable: true},
		&core.TextField{Name: "token", Required: true, Min: 43, Max: 43, AutogeneratePattern: "[a-zA-Z0-9]{43}"},
		&core.RelationField{Name: "created_by", Required: true, CollectionId: users.Id, MaxSelect: 1},
		&core.DateField{Name: "last_accessed_at"},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_shares_token", true, "token", "")
	c.AddIndex("idx_journ_shares_project", false, "project", "")

	return app.Save(c)
}

// applyRules sets the access rules once every collection exists. Splitting
// this from creation is what lets a rule reference journ_members: PocketBase
// resolves @collection references at save time, so the target must already be
// there.
//
// These rules govern direct REST access to the collections. The folio API
// checks the same permissions in its service layer, so they are a second line
// of defence rather than the only one.
func applyRules(app core.App) error {
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	projects.ListRule = strPtr(reachProject("", toRead))
	projects.ViewRule = strPtr(reachProject("", toRead))
	projects.CreateRule = strPtr(me + " != ''")
	projects.UpdateRule = strPtr(reachProject("", toAdmin))
	projects.DeleteRule = strPtr(reachProject("", toAdmin))
	if err := app.Save(projects); err != nil {
		return err
	}

	clients, err := app.FindCollectionByNameOrId(ColClients)
	if err != nil {
		return err
	}
	clientVisible := "(journ_client_members_via_client.user ?= " + me +
		" || journ_domains_via_client.journ_members_via_domain.user ?= " + me +
		" || journ_domains_via_client.journ_projects_via_domain.journ_project_grants_via_project.user ?= " + me + ")"
	clients.ListRule = strPtr(clientVisible)
	clients.ViewRule = strPtr(clientVisible)
	clients.CreateRule = strPtr(me + " != ''")
	if err := app.Save(clients); err != nil {
		return err
	}

	domains, err := app.FindCollectionByNameOrId(ColDomains)
	if err != nil {
		return err
	}
	domains.ListRule = strPtr(domainVisible(""))
	domains.ViewRule = strPtr(domainVisible(""))
	domains.CreateRule = strPtr(me + " != ''")
	if err := app.Save(domains); err != nil {
		return err
	}

	members, err := app.FindCollectionByNameOrId(ColMembers)
	if err != nil {
		return err
	}
	ownRow := "user = " + me
	rosterAdmin := "((domain.journ_members_via_domain.user ?= " + me + " && domain.journ_members_via_domain.role ?= 'owner')" +
		" || " + ownerOfClient("domain.client.") + ")"
	members.ListRule = strPtr(ownRow)
	members.ViewRule = strPtr(ownRow)
	members.CreateRule = strPtr(rosterAdmin)
	members.UpdateRule = strPtr(rosterAdmin)
	members.DeleteRule = strPtr(rosterAdmin)
	if err := app.Save(members); err != nil {
		return err
	}

	for _, name := range []string{ColClientMembers, ColProjectGrants} {
		c, err := app.FindCollectionByNameOrId(name)
		if err != nil {
			return err
		}
		c.ListRule = strPtr(ownRow)
		c.ViewRule = strPtr(ownRow)
		c.CreateRule = nil
		c.UpdateRule = nil
		c.DeleteRule = nil
		if err := app.Save(c); err != nil {
			return err
		}
	}

	for _, join := range []struct{ collection, via string }{
		{ColLinks, "from"},
		{ColIssueTags, "issue"},
		{ColEntryTags, "entry"},
	} {
		c, err := app.FindCollectionByNameOrId(join.collection)
		if err != nil {
			return err
		}
		read := reachProject(join.via+".project.", toRead)
		write := reachProject(join.via+".project.", toWrite)
		c.ListRule = strPtr(read)
		c.ViewRule = strPtr(read)
		c.CreateRule = strPtr(write)
		c.UpdateRule = strPtr(write)
		c.DeleteRule = strPtr(write)
		if err := app.Save(c); err != nil {
			return err
		}
	}

	tags, err := app.FindCollectionByNameOrId(ColTags)
	if err != nil {
		return err
	}
	projectGrants := "domain.journ_projects_via_domain.journ_project_grants_via_project"
	tagWritable := "(" + ownerOfClient("domain.client.") +
		" || (domain.journ_members_via_domain.user ?= " + me + " && domain.journ_members_via_domain.role ?!= 'viewer')" +
		" || (" + projectGrants + ".user ?= " + me + " && " + projectGrants + ".role ?!= 'viewer'))"
	tags.ListRule = strPtr(domainVisible("domain."))
	tags.ViewRule = strPtr(domainVisible("domain."))
	tags.CreateRule = strPtr(tagWritable)
	tags.UpdateRule = strPtr(tagWritable)
	tags.DeleteRule = strPtr(tagWritable)
	if err := app.Save(tags); err != nil {
		return err
	}

	readContent := reachProject("project.", toRead)
	writeContent := reachProject("project.", toWrite)

	shares, err := app.FindCollectionByNameOrId(ColShares)
	if err != nil {
		return err
	}
	shares.ListRule = strPtr(readContent)
	shares.ViewRule = strPtr(readContent)
	shares.CreateRule = strPtr(writeContent + " && created_by = " + me + " && @request.body.token:isset = false" +
		" && ((issue != '' && plan = '' && issue.project = project) || (plan != '' && issue = '' && plan.project = project))")
	shares.UpdateRule = nil
	shares.DeleteRule = strPtr(writeContent)
	if err := app.Save(shares); err != nil {
		return err
	}

	for _, name := range []string{ColPlans, ColIssues, ColEntries} {
		c, err := app.FindCollectionByNameOrId(name)
		if err != nil {
			return err
		}
		c.ListRule = strPtr(readContent)
		c.ViewRule = strPtr(readContent)
		c.CreateRule = strPtr(writeContent)
		c.UpdateRule = strPtr(writeContent)
		c.DeleteRule = strPtr(writeContent)
		if err := app.Save(c); err != nil {
			return err
		}
	}

	for _, name := range []string{ColInterviews, ColInterviewEvents} {
		c, err := app.FindCollectionByNameOrId(name)
		if err != nil {
			return err
		}
		c.ListRule = strPtr(readContent)
		c.ViewRule = strPtr(readContent)
		c.CreateRule = nil
		c.UpdateRule = nil
		c.DeleteRule = nil
		if err := app.Save(c); err != nil {
			return err
		}
	}

	// Knowledge is the deliberate exception to every rule above: signed in is
	// the whole test. The rest of folio hides a record from a non-member, and
	// hides even its existence; a knowledge note is meant to be found by
	// anyone who might need it, so it is not scoped to a roster at all.
	knowledge, err := app.FindCollectionByNameOrId(ColKnowledge)
	if err != nil {
		return err
	}
	signedIn := "@request.auth.id != ''"
	knowledge.ListRule = strPtr(signedIn)
	knowledge.ViewRule = strPtr(signedIn)
	knowledge.CreateRule = strPtr(signedIn)
	knowledge.UpdateRule = strPtr(signedIn)
	knowledge.DeleteRule = strPtr(signedIn)
	if err := app.Save(knowledge); err != nil {
		return err
	}

	if err := applyFeedbackRules(app); err != nil {
		return err
	}
	return applyDecisionRules(app)
}

// ensureKnowledge creates the knowledge base. It is the one collection with no
// domain: a note here is readable and writable by every authenticated user, so
// there is no roster to hang it off.
//
// Tags are a JSON column rather than rows in journ_tags, because a tag there
// belongs to a domain and knowledge belongs to none. The column is written by
// the knowledge repository, which is what makes it safe for the search index
// to read, unlike the identically named dead column on journ_entries.
func ensureKnowledge(app core.App) error {
	if _, ok := find(app, ColKnowledge); ok {
		return nil
	}
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	c := core.NewBaseCollection(ColKnowledge)
	c.Fields.Add(
		// Optional, and deliberately not cascading: a note outlives the
		// project it was learned on, so deleting one detaches rather than
		// destroys, the way deleting a ticket detaches its contents.
		&core.RelationField{Name: "project", CollectionId: projects.Id, CascadeDelete: false, MaxSelect: 1},
		&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`},
		&core.TextField{Name: "title", Required: true, Max: rules.TitleMaxLen, Presentable: true},
		&core.EditorField{Name: "body", MaxSize: rules.BodyMaxLen},
		&core.JSONField{Name: "tags", MaxSize: 4000},
		&core.RelationField{Name: "created_by", Required: true, CollectionId: users.Id, MaxSelect: 1},
	)
	c.Fields.Add(knowledgeFields()...)
	c.Fields.Add(autodates()...)
	// The slug namespace is global, not per project: there is no project to
	// scope it by, and `folio kb get <slug>` has to resolve without one.
	c.AddIndex("idx_journ_knowledge_slug", true, "slug", "")
	c.AddIndex("idx_journ_knowledge_project", false, "project", "")

	return app.Save(c)
}
