package pb

import (
	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/domain/rules"
)

const decisionContentMaxBytes = 5 << 20

var decisionStatuses = []string{"proposed", "accepted", "rejected", "deprecated", "superseded"}

func ensureDecisions(app core.App) error {
	projects, err := app.FindCollectionByNameOrId(ColProjects)
	if err != nil {
		return err
	}
	issues, err := app.FindCollectionByNameOrId(ColIssues)
	if err != nil {
		return err
	}
	interviews, err := app.FindCollectionByNameOrId(ColInterviews)
	if err != nil {
		return err
	}
	users, err := app.FindCollectionByNameOrId(ColUsers)
	if err != nil {
		return err
	}

	decisions, ok := find(app, ColDecisions)
	if !ok {
		c := core.NewBaseCollection(ColDecisions)
		c.Fields.Add(
			&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
			&core.NumberField{Name: "number", Required: true, OnlyInt: true},
			&core.TextField{Name: "slug", Required: true, Max: rules.SlugMaxLen, Pattern: `^[a-z0-9]+(-[a-z0-9]+)*$`},
			&core.TextField{Name: "title", Required: true, Max: rules.TitleMaxLen, Presentable: true},
			&core.SelectField{Name: "status", Required: true, MaxSelect: 1, Values: decisionStatuses},
			&core.JSONField{Name: "content", MaxSize: decisionContentMaxBytes},
			&core.NumberField{Name: "version", Required: true, OnlyInt: true},
			&core.RelationField{Name: "issue", CollectionId: issues.Id, CascadeDelete: false, MaxSelect: 1},
			&core.RelationField{Name: "interview", CollectionId: interviews.Id, CascadeDelete: false, MaxSelect: 1},
			&core.TextField{Name: "question", Max: rules.QuestionIDMaxLen},
			&core.DateField{Name: "decided_at"},
			&core.RelationField{Name: "created_by", CollectionId: users.Id, MaxSelect: 1},
		)
		c.Fields.Add(autodates()...)
		c.AddIndex("idx_journ_decisions_number", true, "project, number", "")
		c.AddIndex("idx_journ_decisions_slug", true, "project, slug", "")
		if err := app.Save(c); err != nil {
			return err
		}
		c.Fields.Add(
			&core.RelationField{Name: "supersedes", CollectionId: c.Id, CascadeDelete: false, MaxSelect: 1},
			&core.RelationField{Name: "superseded_by", CollectionId: c.Id, CascadeDelete: false, MaxSelect: 1},
		)
		if err := app.Save(c); err != nil {
			return err
		}
		decisions = c
	}

	if _, ok := find(app, ColDecisionVersions); ok {
		return nil
	}
	c := core.NewBaseCollection(ColDecisionVersions)
	c.Fields.Add(
		&core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1},
		&core.RelationField{Name: "decision", Required: true, CollectionId: decisions.Id, CascadeDelete: true, MaxSelect: 1},
		&core.NumberField{Name: "version", Required: true, OnlyInt: true},
		&core.SelectField{Name: "status", Required: true, MaxSelect: 1, Values: decisionStatuses},
		&core.JSONField{Name: "content", MaxSize: decisionContentMaxBytes},
		&core.RelationField{Name: "author", CollectionId: users.Id, MaxSelect: 1},
		&core.DateField{Name: "at", Required: true},
	)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_decision_versions_version", true, "decision, version", "")
	return app.Save(c)
}

func applyDecisionRules(app core.App) error {
	read := reachProject("project.", toRead)
	for _, name := range []string{ColDecisions, ColDecisionVersions} {
		c, err := app.FindCollectionByNameOrId(name)
		if err != nil {
			return err
		}
		c.ListRule = strPtr(read)
		c.ViewRule = strPtr(read)
		c.CreateRule = nil
		c.UpdateRule = nil
		c.DeleteRule = nil
		if err := app.Save(c); err != nil {
			return err
		}
	}
	return nil
}
