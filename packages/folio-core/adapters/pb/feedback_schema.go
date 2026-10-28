package pb

import (
	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

var feedbackStatuses = []string{
	string(domain.FeedbackOpen), string(domain.FeedbackResolved), string(domain.FeedbackDismissed),
}

var correctionStatuses = []string{
	string(domain.CorrectionPending), string(domain.CorrectionAccepted), string(domain.CorrectionDismissed),
}

func ensureFeedback(app core.App) error {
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

	project := func() core.Field {
		return &core.RelationField{Name: "project", Required: true, CollectionId: projects.Id, CascadeDelete: true, MaxSelect: 1}
	}
	widgetID := func() core.Field {
		return &core.TextField{Name: "widget_id", Required: true, Min: 1, Max: rules.WidgetIDMaxLen}
	}
	author := func() core.Field {
		return &core.RelationField{Name: "author", CollectionId: users.Id, MaxSelect: 1}
	}
	stamps := func() []core.Field {
		return []core.Field{
			&core.NumberField{Name: "created_ms", Required: true, OnlyInt: true},
			&core.NumberField{Name: "updated_ms", OnlyInt: true},
		}
	}
	pinned := func() []core.Field {
		return []core.Field{
			&core.TextField{Name: "host", Required: true, Max: rules.HostMaxLen},
			&core.TextField{Name: "page", Required: true, Max: rules.PageMaxLen},
			&core.JSONField{Name: "anchor", Required: true, MaxSize: rules.AnchorMaxBytes},
			&core.SelectField{Name: "status", Required: true, MaxSelect: 1, Values: feedbackStatuses},
			&core.RelationField{Name: "issue", CollectionId: issues.Id, MaxSelect: 1},
		}
	}

	if _, ok := find(app, ColProjectSites); !ok {
		c := core.NewBaseCollection(ColProjectSites)
		c.Fields.Add(project(), &core.TextField{Name: "host", Required: true, Max: rules.HostMaxLen, Presentable: true})
		c.Fields.Add(autodates()...)
		c.AddIndex("idx_journ_project_sites_host", true, "host", "")
		c.AddIndex("idx_journ_project_sites_project", false, "project", "")
		if err := app.Save(c); err != nil {
			return err
		}
	}

	threads, ok := find(app, ColFeedbackThreads)
	if !ok {
		threads = core.NewBaseCollection(ColFeedbackThreads)
		threads.Fields.Add(project(), widgetID(), author())
		threads.Fields.Add(pinned()...)
		threads.Fields.Add(stamps()...)
		threads.Fields.Add(autodates()...)
		threads.AddIndex("idx_journ_feedback_threads_widget", true, "widget_id", "")
		threads.AddIndex("idx_journ_feedback_threads_page", false, "project, host, page", "")
		if err := app.Save(threads); err != nil {
			return err
		}
	}

	if _, ok := find(app, ColFeedbackMessages); !ok {
		c := core.NewBaseCollection(ColFeedbackMessages)
		c.Fields.Add(
			project(),
			&core.RelationField{Name: "thread", Required: true, CollectionId: threads.Id, CascadeDelete: true, MaxSelect: 1},
			widgetID(),
			author(),
			&core.TextField{Name: "content", Required: true, Max: rules.FeedbackContentMaxLen},
		)
		c.Fields.Add(stamps()...)
		c.Fields.Add(autodates()...)
		c.AddIndex("idx_journ_feedback_messages_widget", true, "widget_id", "")
		c.AddIndex("idx_journ_feedback_messages_thread", false, "thread", "")
		if err := app.Save(c); err != nil {
			return err
		}
	}

	docs, ok := find(app, ColFeedbackDocs)
	if !ok {
		docs = core.NewBaseCollection(ColFeedbackDocs)
		docs.Fields.Add(project(), widgetID(), author(), &core.TextField{Name: "content", Required: true, Max: rules.FeedbackContentMaxLen})
		docs.Fields.Add(pinned()...)
		docs.Fields.Add(stamps()...)
		docs.Fields.Add(autodates()...)
		docs.AddIndex("idx_journ_feedback_docs_widget", true, "widget_id", "")
		docs.AddIndex("idx_journ_feedback_docs_page", false, "project, host, page", "")
		if err := app.Save(docs); err != nil {
			return err
		}
	}

	if _, ok := find(app, ColFeedbackCorrections); ok {
		return nil
	}
	c := core.NewBaseCollection(ColFeedbackCorrections)
	c.Fields.Add(
		project(),
		&core.RelationField{Name: "doc", Required: true, CollectionId: docs.Id, CascadeDelete: true, MaxSelect: 1},
		widgetID(),
		author(),
		&core.TextField{Name: "content", Required: true, Max: rules.FeedbackContentMaxLen},
		&core.SelectField{Name: "status", Required: true, MaxSelect: 1, Values: correctionStatuses},
	)
	c.Fields.Add(stamps()...)
	c.Fields.Add(autodates()...)
	c.AddIndex("idx_journ_feedback_corrections_widget", true, "widget_id", "")
	c.AddIndex("idx_journ_feedback_corrections_doc", false, "doc", "")
	return app.Save(c)
}

func applyFeedbackRules(app core.App) error {
	read := reachProject("project.", toRead)
	for _, name := range []string{ColFeedbackThreads, ColFeedbackMessages, ColFeedbackDocs, ColFeedbackCorrections} {
		c, err := app.FindCollectionByNameOrId(name)
		if err != nil {
			return err
		}
		c.ListRule = strPtr(read)
		c.ViewRule = strPtr(read)
		c.CreateRule = strPtr(read)
		c.UpdateRule = strPtr(read)
		c.DeleteRule = strPtr(read)
		if err := app.Save(c); err != nil {
			return err
		}
	}

	sites, err := app.FindCollectionByNameOrId(ColProjectSites)
	if err != nil {
		return err
	}
	admin := reachProject("project.", toAdmin)
	sites.ListRule = strPtr(read)
	sites.ViewRule = strPtr(read)
	sites.CreateRule = strPtr(admin)
	sites.UpdateRule = strPtr(admin)
	sites.DeleteRule = strPtr(admin)
	return app.Save(sites)
}
