package pb

import (
	"context"
	"encoding/json"
	"fmt"

	"ganigeorgiev.com/pocketbase/dbx"
	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

type ProjectSiteRepository struct {
	app core.App
}

func NewProjectSiteRepository(app core.App) *ProjectSiteRepository {
	return &ProjectSiteRepository{app: app}
}

var _ ports.ProjectSiteRepository = (*ProjectSiteRepository)(nil)

func (r *ProjectSiteRepository) ByHost(_ context.Context, host string) (domain.ProjectSite, error) {
	rec, err := r.app.FindFirstRecordByData(ColProjectSites, "host", host)
	if err != nil {
		return domain.ProjectSite{}, mapErr(err)
	}
	return toSite(rec), nil
}

type FeedbackRepository struct {
	app core.App
}

func NewFeedbackRepository(app core.App) *FeedbackRepository {
	return &FeedbackRepository{app: app}
}

var _ ports.FeedbackRepository = (*FeedbackRepository)(nil)

type storedAnchor struct {
	XPath       string `json:"xpath"`
	OffsetRatio struct {
		X float64 `json:"x"`
		Y float64 `json:"y"`
	} `json:"offsetRatio"`
}

func setAnchor(rec *core.Record, a domain.FeedbackAnchor) {
	stored := storedAnchor{XPath: a.XPath}
	stored.OffsetRatio.X = a.OffsetX
	stored.OffsetRatio.Y = a.OffsetY
	rec.Set("anchor", stored)
	rec.Set("page", a.Page)
}

func anchorOf(rec *core.Record) (domain.FeedbackAnchor, error) {
	var stored storedAnchor
	if err := json.Unmarshal([]byte(rec.GetString("anchor")), &stored); err != nil {
		return domain.FeedbackAnchor{}, fmt.Errorf("%s %s: read anchor: %w", rec.Collection().Name, rec.Id, err)
	}
	return domain.FeedbackAnchor{XPath: stored.XPath, OffsetX: stored.OffsetRatio.X, OffsetY: stored.OffsetRatio.Y, Page: rec.GetString("page")}, nil
}

func setOptional(rec *core.Record, field, value string) {
	if value != "" {
		rec.Set(field, value)
		return
	}
	rec.Set(field, nil)
}

func applyPinned(rec *core.Record, project domain.ProjectID, widgetID, host string, anchor domain.FeedbackAnchor, status domain.FeedbackStatus, issue domain.IssueID, author domain.UserID, createdMs, updatedMs int64) {
	rec.Set("project", string(project))
	rec.Set("widget_id", widgetID)
	rec.Set("host", host)
	setAnchor(rec, anchor)
	rec.Set("status", string(status))
	setOptional(rec, "issue", string(issue))
	setOptional(rec, "author", string(author))
	rec.Set("created_ms", createdMs)
	rec.Set("updated_ms", updatedMs)
}

func toThread(rec *core.Record) (domain.FeedbackThread, error) {
	anchor, err := anchorOf(rec)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	return domain.FeedbackThread{
		ID:        domain.FeedbackThreadID(rec.Id),
		ProjectID: domain.ProjectID(rec.GetString("project")),
		WidgetID:  rec.GetString("widget_id"),
		Host:      rec.GetString("host"),
		Anchor:    anchor,
		Status:    domain.FeedbackStatus(rec.GetString("status")),
		IssueID:   domain.IssueID(rec.GetString("issue")),
		Author:    domain.UserID(rec.GetString("author")),
		CreatedMs: int64(rec.GetInt("created_ms")),
		UpdatedMs: int64(rec.GetInt("updated_ms")),
	}, nil
}

func toMessage(rec *core.Record) domain.FeedbackMessage {
	return domain.FeedbackMessage{
		ID:        domain.FeedbackMessageID(rec.Id),
		ProjectID: domain.ProjectID(rec.GetString("project")),
		ThreadID:  domain.FeedbackThreadID(rec.GetString("thread")),
		WidgetID:  rec.GetString("widget_id"),
		Author:    domain.UserID(rec.GetString("author")),
		Content:   rec.GetString("content"),
		CreatedMs: int64(rec.GetInt("created_ms")),
		UpdatedMs: int64(rec.GetInt("updated_ms")),
	}
}

func taken(app core.App, collection, widgetID string) bool {
	_, err := app.FindFirstRecordByData(collection, "widget_id", widgetID)
	return err == nil
}

func saveMessage(app core.App, m domain.FeedbackMessage) (domain.FeedbackMessage, error) {
	if taken(app, ColFeedbackMessages, m.WidgetID) {
		return domain.FeedbackMessage{}, domain.ErrConflict
	}
	collection, err := app.FindCollectionByNameOrId(ColFeedbackMessages)
	if err != nil {
		return domain.FeedbackMessage{}, mapErr(err)
	}
	rec := core.NewRecord(collection)
	if m.ID != "" {
		rec.Id = string(m.ID)
	}
	rec.Set("project", string(m.ProjectID))
	rec.Set("thread", string(m.ThreadID))
	rec.Set("widget_id", m.WidgetID)
	setOptional(rec, "author", string(m.Author))
	rec.Set("content", m.Content)
	rec.Set("created_ms", m.CreatedMs)
	rec.Set("updated_ms", m.UpdatedMs)
	if err := app.Save(rec); err != nil {
		return domain.FeedbackMessage{}, mapErr(err)
	}
	return toMessage(rec), nil
}

func (r *FeedbackRepository) withMessages(threads []domain.FeedbackThread, filter string, params dbx.Params) ([]domain.FeedbackThread, error) {
	records, err := r.app.FindRecordsByFilter(ColFeedbackMessages, filter, "created_ms", 0, 0, params)
	if err != nil {
		return nil, mapErr(err)
	}
	byThread := map[domain.FeedbackThreadID][]domain.FeedbackMessage{}
	for _, rec := range records {
		m := toMessage(rec)
		byThread[m.ThreadID] = append(byThread[m.ThreadID], m)
	}
	for i := range threads {
		threads[i].Messages = byThread[threads[i].ID]
	}
	return threads, nil
}

func (r *FeedbackRepository) ListThreads(_ context.Context, project domain.ProjectID, host, page string) ([]domain.FeedbackThread, error) {
	params := dbx.Params{"project": string(project), "host": host, "page": page}
	records, err := r.app.FindRecordsByFilter(ColFeedbackThreads, "project = {:project} && host = {:host} && page = {:page}", "created_ms", 0, 0, params)
	if err != nil {
		return nil, mapErr(err)
	}
	threads := make([]domain.FeedbackThread, 0, len(records))
	for _, rec := range records {
		thread, err := toThread(rec)
		if err != nil {
			return nil, err
		}
		threads = append(threads, thread)
	}
	return r.withMessages(threads, "thread.project = {:project} && thread.host = {:host} && thread.page = {:page}", params)
}

func (r *FeedbackRepository) threadByID(id domain.FeedbackThreadID) (domain.FeedbackThread, error) {
	rec, err := r.app.FindRecordById(ColFeedbackThreads, string(id))
	if err != nil {
		return domain.FeedbackThread{}, mapErr(err)
	}
	return r.loadThread(rec)
}

func (r *FeedbackRepository) loadThread(rec *core.Record) (domain.FeedbackThread, error) {
	thread, err := toThread(rec)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	threads, err := r.withMessages([]domain.FeedbackThread{thread}, "thread = {:thread}", dbx.Params{"thread": rec.Id})
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	return threads[0], nil
}

func (r *FeedbackRepository) ThreadByWidgetID(_ context.Context, widgetID string) (domain.FeedbackThread, error) {
	rec, err := r.app.FindFirstRecordByData(ColFeedbackThreads, "widget_id", widgetID)
	if err != nil {
		return domain.FeedbackThread{}, mapErr(err)
	}
	return r.loadThread(rec)
}

func (r *FeedbackRepository) CreateThread(_ context.Context, t domain.FeedbackThread) (domain.FeedbackThread, error) {
	var id domain.FeedbackThreadID
	err := r.app.RunInTransaction(func(tx core.App) error {
		if taken(tx, ColFeedbackThreads, t.WidgetID) {
			return domain.ErrConflict
		}
		collection, err := tx.FindCollectionByNameOrId(ColFeedbackThreads)
		if err != nil {
			return mapErr(err)
		}
		rec := core.NewRecord(collection)
		if t.ID != "" {
			rec.Id = string(t.ID)
		}
		applyPinned(rec, t.ProjectID, t.WidgetID, t.Host, t.Anchor, t.Status, t.IssueID, t.Author, t.CreatedMs, t.UpdatedMs)
		if err := tx.Save(rec); err != nil {
			return mapErr(err)
		}
		id = domain.FeedbackThreadID(rec.Id)
		for _, m := range t.Messages {
			m.ThreadID = id
			if _, err := saveMessage(tx, m); err != nil {
				return err
			}
		}
		return nil
	})
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	return r.threadByID(id)
}

func (r *FeedbackRepository) UpdateThread(_ context.Context, t domain.FeedbackThread) (domain.FeedbackThread, error) {
	rec, err := r.app.FindRecordById(ColFeedbackThreads, string(t.ID))
	if err != nil {
		return domain.FeedbackThread{}, mapErr(err)
	}
	applyPinned(rec, t.ProjectID, t.WidgetID, t.Host, t.Anchor, t.Status, t.IssueID, t.Author, t.CreatedMs, t.UpdatedMs)
	if err := r.app.Save(rec); err != nil {
		return domain.FeedbackThread{}, mapErr(err)
	}
	return r.loadThread(rec)
}

func (r *FeedbackRepository) deleteByID(collection, id string) error {
	rec, err := r.app.FindRecordById(collection, id)
	if err != nil {
		return mapErr(err)
	}
	return mapErr(r.app.Delete(rec))
}

func (r *FeedbackRepository) DeleteThread(_ context.Context, id domain.FeedbackThreadID) error {
	return r.deleteByID(ColFeedbackThreads, string(id))
}

func (r *FeedbackRepository) AddMessage(_ context.Context, m domain.FeedbackMessage) (domain.FeedbackMessage, error) {
	return saveMessage(r.app, m)
}

func (r *FeedbackRepository) DeleteMessage(_ context.Context, id domain.FeedbackMessageID) error {
	return r.deleteByID(ColFeedbackMessages, string(id))
}

func toDoc(rec *core.Record) (domain.FeedbackDoc, error) {
	anchor, err := anchorOf(rec)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	return domain.FeedbackDoc{
		ID:        domain.FeedbackDocID(rec.Id),
		ProjectID: domain.ProjectID(rec.GetString("project")),
		WidgetID:  rec.GetString("widget_id"),
		Host:      rec.GetString("host"),
		Anchor:    anchor,
		Status:    domain.FeedbackStatus(rec.GetString("status")),
		IssueID:   domain.IssueID(rec.GetString("issue")),
		Author:    domain.UserID(rec.GetString("author")),
		Content:   rec.GetString("content"),
		CreatedMs: int64(rec.GetInt("created_ms")),
		UpdatedMs: int64(rec.GetInt("updated_ms")),
	}, nil
}

func toCorrection(rec *core.Record) domain.FeedbackCorrection {
	return domain.FeedbackCorrection{
		ID:        domain.FeedbackCorrectionID(rec.Id),
		ProjectID: domain.ProjectID(rec.GetString("project")),
		DocID:     domain.FeedbackDocID(rec.GetString("doc")),
		WidgetID:  rec.GetString("widget_id"),
		Author:    domain.UserID(rec.GetString("author")),
		Content:   rec.GetString("content"),
		Status:    domain.CorrectionStatus(rec.GetString("status")),
		CreatedMs: int64(rec.GetInt("created_ms")),
		UpdatedMs: int64(rec.GetInt("updated_ms")),
	}
}

func applyDoc(rec *core.Record, d domain.FeedbackDoc) {
	applyPinned(rec, d.ProjectID, d.WidgetID, d.Host, d.Anchor, d.Status, d.IssueID, d.Author, d.CreatedMs, d.UpdatedMs)
	rec.Set("content", d.Content)
}

func applyCorrection(rec *core.Record, c domain.FeedbackCorrection) {
	rec.Set("project", string(c.ProjectID))
	rec.Set("doc", string(c.DocID))
	rec.Set("widget_id", c.WidgetID)
	setOptional(rec, "author", string(c.Author))
	rec.Set("content", c.Content)
	rec.Set("status", string(c.Status))
	rec.Set("created_ms", c.CreatedMs)
	rec.Set("updated_ms", c.UpdatedMs)
}

func (r *FeedbackRepository) withCorrections(docs []domain.FeedbackDoc, filter string, params dbx.Params) ([]domain.FeedbackDoc, error) {
	records, err := r.app.FindRecordsByFilter(ColFeedbackCorrections, filter, "created_ms", 0, 0, params)
	if err != nil {
		return nil, mapErr(err)
	}
	byDoc := map[domain.FeedbackDocID][]domain.FeedbackCorrection{}
	for _, rec := range records {
		c := toCorrection(rec)
		byDoc[c.DocID] = append(byDoc[c.DocID], c)
	}
	for i := range docs {
		docs[i].Corrections = byDoc[docs[i].ID]
	}
	return docs, nil
}

func (r *FeedbackRepository) loadDoc(rec *core.Record) (domain.FeedbackDoc, error) {
	doc, err := toDoc(rec)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	docs, err := r.withCorrections([]domain.FeedbackDoc{doc}, "doc = {:doc}", dbx.Params{"doc": rec.Id})
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	return docs[0], nil
}

func (r *FeedbackRepository) ListDocs(_ context.Context, project domain.ProjectID, host, page string) ([]domain.FeedbackDoc, error) {
	params := dbx.Params{"project": string(project), "host": host, "page": page}
	records, err := r.app.FindRecordsByFilter(ColFeedbackDocs, "project = {:project} && host = {:host} && page = {:page}", "created_ms", 0, 0, params)
	if err != nil {
		return nil, mapErr(err)
	}
	docs := make([]domain.FeedbackDoc, 0, len(records))
	for _, rec := range records {
		doc, err := toDoc(rec)
		if err != nil {
			return nil, err
		}
		docs = append(docs, doc)
	}
	return r.withCorrections(docs, "doc.project = {:project} && doc.host = {:host} && doc.page = {:page}", params)
}

func (r *FeedbackRepository) DocByWidgetID(_ context.Context, widgetID string) (domain.FeedbackDoc, error) {
	rec, err := r.app.FindFirstRecordByData(ColFeedbackDocs, "widget_id", widgetID)
	if err != nil {
		return domain.FeedbackDoc{}, mapErr(err)
	}
	return r.loadDoc(rec)
}

func (r *FeedbackRepository) CreateDoc(_ context.Context, d domain.FeedbackDoc) (domain.FeedbackDoc, error) {
	if taken(r.app, ColFeedbackDocs, d.WidgetID) {
		return domain.FeedbackDoc{}, domain.ErrConflict
	}
	collection, err := r.app.FindCollectionByNameOrId(ColFeedbackDocs)
	if err != nil {
		return domain.FeedbackDoc{}, mapErr(err)
	}
	rec := core.NewRecord(collection)
	if d.ID != "" {
		rec.Id = string(d.ID)
	}
	applyDoc(rec, d)
	if err := r.app.Save(rec); err != nil {
		return domain.FeedbackDoc{}, mapErr(err)
	}
	return r.loadDoc(rec)
}

func (r *FeedbackRepository) UpdateDoc(_ context.Context, d domain.FeedbackDoc) (domain.FeedbackDoc, error) {
	rec, err := r.app.FindRecordById(ColFeedbackDocs, string(d.ID))
	if err != nil {
		return domain.FeedbackDoc{}, mapErr(err)
	}
	applyDoc(rec, d)
	if err := r.app.Save(rec); err != nil {
		return domain.FeedbackDoc{}, mapErr(err)
	}
	return r.loadDoc(rec)
}

func (r *FeedbackRepository) DeleteDoc(_ context.Context, id domain.FeedbackDocID) error {
	return r.deleteByID(ColFeedbackDocs, string(id))
}

func (r *FeedbackRepository) AddCorrection(_ context.Context, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error) {
	if taken(r.app, ColFeedbackCorrections, c.WidgetID) {
		return domain.FeedbackCorrection{}, domain.ErrConflict
	}
	collection, err := r.app.FindCollectionByNameOrId(ColFeedbackCorrections)
	if err != nil {
		return domain.FeedbackCorrection{}, mapErr(err)
	}
	rec := core.NewRecord(collection)
	if c.ID != "" {
		rec.Id = string(c.ID)
	}
	applyCorrection(rec, c)
	if err := r.app.Save(rec); err != nil {
		return domain.FeedbackCorrection{}, mapErr(err)
	}
	return toCorrection(rec), nil
}

func (r *FeedbackRepository) UpdateCorrection(_ context.Context, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error) {
	rec, err := r.app.FindRecordById(ColFeedbackCorrections, string(c.ID))
	if err != nil {
		return domain.FeedbackCorrection{}, mapErr(err)
	}
	applyCorrection(rec, c)
	if err := r.app.Save(rec); err != nil {
		return domain.FeedbackCorrection{}, mapErr(err)
	}
	return toCorrection(rec), nil
}

func (r *FeedbackRepository) DeleteCorrection(_ context.Context, id domain.FeedbackCorrectionID) error {
	return r.deleteByID(ColFeedbackCorrections, string(id))
}

func toSite(rec *core.Record) domain.ProjectSite {
	return domain.ProjectSite{
		ID:        domain.ProjectSiteID(rec.Id),
		ProjectID: domain.ProjectID(rec.GetString("project")),
		Host:      rec.GetString("host"),
	}
}

func (r *ProjectSiteRepository) ListByProject(_ context.Context, project domain.ProjectID) ([]domain.ProjectSite, error) {
	records, err := r.app.FindRecordsByFilter(ColProjectSites, "project = {:project}", "host", 0, 0, dbx.Params{"project": string(project)})
	if err != nil {
		return nil, mapErr(err)
	}
	out := make([]domain.ProjectSite, 0, len(records))
	for _, rec := range records {
		out = append(out, toSite(rec))
	}
	return out, nil
}

func (r *ProjectSiteRepository) Create(_ context.Context, s domain.ProjectSite) (domain.ProjectSite, error) {
	if _, err := r.app.FindFirstRecordByData(ColProjectSites, "host", s.Host); err == nil {
		return domain.ProjectSite{}, domain.ErrConflict
	}
	collection, err := r.app.FindCollectionByNameOrId(ColProjectSites)
	if err != nil {
		return domain.ProjectSite{}, mapErr(err)
	}
	rec := core.NewRecord(collection)
	if s.ID != "" {
		rec.Id = string(s.ID)
	}
	rec.Set("project", string(s.ProjectID))
	rec.Set("host", s.Host)
	if err := r.app.Save(rec); err != nil {
		return domain.ProjectSite{}, mapErr(err)
	}
	return toSite(rec), nil
}

func (r *ProjectSiteRepository) Delete(_ context.Context, id domain.ProjectSiteID) error {
	rec, err := r.app.FindRecordById(ColProjectSites, string(id))
	if err != nil {
		return mapErr(err)
	}
	return mapErr(r.app.Delete(rec))
}

func projectFilter(includeDismissed bool) string {
	if includeDismissed {
		return "project = {:project}"
	}
	return "project = {:project} && status != 'dismissed'"
}

func (r *FeedbackRepository) ListProjectThreads(_ context.Context, project domain.ProjectID, includeDismissed bool) ([]domain.FeedbackThread, error) {
	params := dbx.Params{"project": string(project)}
	records, err := r.app.FindRecordsByFilter(ColFeedbackThreads, projectFilter(includeDismissed), "-created_ms", 0, 0, params)
	if err != nil {
		return nil, mapErr(err)
	}
	threads := make([]domain.FeedbackThread, 0, len(records))
	for _, rec := range records {
		thread, err := toThread(rec)
		if err != nil {
			return nil, err
		}
		threads = append(threads, thread)
	}
	return r.withMessages(threads, "project = {:project}", params)
}

func (r *FeedbackRepository) ListProjectDocs(_ context.Context, project domain.ProjectID, includeDismissed bool) ([]domain.FeedbackDoc, error) {
	params := dbx.Params{"project": string(project)}
	records, err := r.app.FindRecordsByFilter(ColFeedbackDocs, projectFilter(includeDismissed), "-created_ms", 0, 0, params)
	if err != nil {
		return nil, mapErr(err)
	}
	docs := make([]domain.FeedbackDoc, 0, len(records))
	for _, rec := range records {
		doc, err := toDoc(rec)
		if err != nil {
			return nil, err
		}
		docs = append(docs, doc)
	}
	return r.withCorrections(docs, "project = {:project}", params)
}
