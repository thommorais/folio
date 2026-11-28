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

type DecisionRepository struct {
	app core.App
}

func NewDecisionRepository(app core.App) *DecisionRepository {
	return &DecisionRepository{app: app}
}

var _ ports.DecisionRepository = (*DecisionRepository)(nil)

func readContent(rec *core.Record) (domain.DecisionContent, error) {
	var content domain.DecisionContent
	if raw := rec.GetString("content"); raw != "" && raw != "null" {
		if err := json.Unmarshal([]byte(raw), &content); err != nil {
			return content, fmt.Errorf("%s %s: read content: %w", rec.Collection().Name, rec.Id, err)
		}
	}
	return content, nil
}

func toDecision(rec *core.Record) (domain.Decision, error) {
	content, err := readContent(rec)
	if err != nil {
		return domain.Decision{}, err
	}
	return domain.Decision{
		ID:           domain.DecisionID(rec.Id),
		ProjectID:    domain.ProjectID(rec.GetString("project")),
		Number:       rec.GetInt("number"),
		Slug:         rec.GetString("slug"),
		Status:       domain.DecisionStatus(rec.GetString("status")),
		Content:      content,
		Version:      rec.GetInt("version"),
		IssueID:      domain.IssueID(rec.GetString("issue")),
		InterviewID:  domain.InterviewID(rec.GetString("interview")),
		QuestionID:   rec.GetString("question"),
		Supersedes:   domain.DecisionID(rec.GetString("supersedes")),
		SupersededBy: domain.DecisionID(rec.GetString("superseded_by")),
		DecidedAt:    timePtr(rec.GetDateTime("decided_at")),
		CreatedBy:    domain.UserID(rec.GetString("created_by")),
		CreatedAt:    rec.GetDateTime("created").Time(),
		UpdatedAt:    rec.GetDateTime("updated").Time(),
	}, nil
}

func applyDecision(rec *core.Record, d domain.Decision) {
	rec.Set("project", string(d.ProjectID))
	rec.Set("number", d.Number)
	rec.Set("slug", d.Slug)
	rec.Set("title", d.Content.Title)
	rec.Set("status", string(d.Status))
	rec.Set("content", d.Content)
	rec.Set("version", d.Version)
	rec.Set("issue", string(d.IssueID))
	rec.Set("interview", string(d.InterviewID))
	rec.Set("question", d.QuestionID)
	rec.Set("supersedes", string(d.Supersedes))
	rec.Set("superseded_by", string(d.SupersededBy))
	setDate(rec, "decided_at", d.DecidedAt)
	if d.CreatedBy != "" {
		rec.Set("created_by", string(d.CreatedBy))
	}
}

func toDecisionVersion(rec *core.Record) (domain.DecisionVersion, error) {
	content, err := readContent(rec)
	if err != nil {
		return domain.DecisionVersion{}, err
	}
	return domain.DecisionVersion{
		ID:         domain.DecisionVersionID(rec.Id),
		DecisionID: domain.DecisionID(rec.GetString("decision")),
		Version:    rec.GetInt("version"),
		Status:     domain.DecisionStatus(rec.GetString("status")),
		Content:    content,
		Author:     domain.UserID(rec.GetString("author")),
		CreatedAt:  rec.GetDateTime("at").Time(),
	}, nil
}

func saveVersion(tx core.App, project domain.ProjectID, v domain.DecisionVersion) error {
	collection, err := tx.FindCollectionByNameOrId(ColDecisionVersions)
	if err != nil {
		return err
	}
	rec := core.NewRecord(collection)
	rec.Set("project", string(project))
	rec.Set("decision", string(v.DecisionID))
	rec.Set("version", v.Version)
	rec.Set("status", string(v.Status))
	rec.Set("content", v.Content)
	if v.Author != "" {
		rec.Set("author", string(v.Author))
	}
	setDate(rec, "at", &v.CreatedAt)
	return tx.Save(rec)
}

func (r *DecisionRepository) Create(ctx context.Context, d domain.Decision) (domain.Decision, error) {
	var created domain.Decision
	err := r.app.RunInTransaction(func(tx core.App) error {
		var last int
		if err := tx.DB().NewQuery("SELECT COALESCE(MAX(number), 0) FROM " + ColDecisions + " WHERE project = {:project}").
			Bind(dbx.Params{"project": string(d.ProjectID)}).Row(&last); err != nil {
			return err
		}
		collection, err := tx.FindCollectionByNameOrId(ColDecisions)
		if err != nil {
			return err
		}
		rec := core.NewRecord(collection)
		if d.ID != "" {
			rec.Id = string(d.ID)
		}
		d.Number = last + 1
		d.Version = 1
		applyDecision(rec, d)
		if err := tx.Save(rec); err != nil {
			return err
		}
		if created, err = toDecision(rec); err != nil {
			return err
		}
		return saveVersion(tx, created.ProjectID, domain.DecisionVersion{
			DecisionID: created.ID,
			Version:    1,
			Status:     created.Status,
			Content:    created.Content,
			Author:     created.CreatedBy,
			CreatedAt:  created.CreatedAt,
		})
	})
	if err != nil {
		return domain.Decision{}, mapErr(err)
	}
	return created, nil
}

func (r *DecisionRepository) GetByID(ctx context.Context, id domain.DecisionID) (domain.Decision, error) {
	rec, err := r.app.FindRecordById(ColDecisions, string(id))
	if err != nil {
		return domain.Decision{}, mapErr(err)
	}
	return toDecision(rec)
}

func (r *DecisionRepository) GetByNumber(ctx context.Context, project domain.ProjectID, number int) (domain.Decision, error) {
	rec, err := r.app.FindFirstRecordByFilter(ColDecisions, "project = {:project} && number = {:number}",
		dbx.Params{"project": string(project), "number": number})
	if err != nil {
		return domain.Decision{}, mapErr(err)
	}
	return toDecision(rec)
}

func (r *DecisionRepository) List(ctx context.Context, project domain.ProjectID, f domain.DecisionFilter) ([]domain.Decision, error) {
	filter := "project = {:project}"
	params := dbx.Params{"project": string(project)}
	if f.Status != "" {
		filter += " && status = {:status}"
		params["status"] = string(f.Status)
	}
	if f.InterviewID != "" {
		filter += " && interview = {:interview}"
		params["interview"] = string(f.InterviewID)
	}
	if f.Search != "" {
		filter += " && title ~ {:search}"
		params["search"] = f.Search
	}
	records, err := r.app.FindRecordsByFilter(ColDecisions, filter, "number", f.Limit, f.Offset, params)
	if err != nil {
		return nil, mapErr(err)
	}
	out := make([]domain.Decision, 0, len(records))
	for _, rec := range records {
		d, err := toDecision(rec)
		if err != nil {
			return nil, err
		}
		out = append(out, d)
	}
	return out, nil
}

func updateDecision(tx core.App, d domain.Decision, v domain.DecisionVersion) (domain.Decision, error) {
	rec, err := tx.FindRecordById(ColDecisions, string(d.ID))
	if err != nil {
		return domain.Decision{}, err
	}
	if v.DecisionID != d.ID || v.Version != d.Version || rec.GetInt("version") != d.Version-1 {
		return domain.Decision{}, fmt.Errorf("%w: decision %s changed since version %d", domain.ErrConflict, d.ID, d.Version-1)
	}
	applyDecision(rec, d)
	if err := tx.Save(rec); err != nil {
		return domain.Decision{}, err
	}
	if err := saveVersion(tx, d.ProjectID, v); err != nil {
		return domain.Decision{}, err
	}
	return toDecision(rec)
}

func (r *DecisionRepository) Update(ctx context.Context, d domain.Decision, v domain.DecisionVersion) (domain.Decision, error) {
	var updated domain.Decision
	err := r.app.RunInTransaction(func(tx core.App) error {
		var err error
		updated, err = updateDecision(tx, d, v)
		return err
	})
	if err != nil {
		return domain.Decision{}, mapErr(err)
	}
	return updated, nil
}

func (r *DecisionRepository) Supersede(ctx context.Context, replacement domain.Decision, rv domain.DecisionVersion, old domain.Decision, ov domain.DecisionVersion) error {
	return mapErr(r.app.RunInTransaction(func(tx core.App) error {
		if _, err := updateDecision(tx, replacement, rv); err != nil {
			return err
		}
		_, err := updateDecision(tx, old, ov)
		return err
	}))
}

func (r *DecisionRepository) Versions(ctx context.Context, id domain.DecisionID) ([]domain.DecisionVersion, error) {
	records, err := r.app.FindRecordsByFilter(ColDecisionVersions, "decision = {:decision}", "version", 0, 0,
		dbx.Params{"decision": string(id)})
	if err != nil {
		return nil, mapErr(err)
	}
	out := make([]domain.DecisionVersion, 0, len(records))
	for _, rec := range records {
		v, err := toDecisionVersion(rec)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}
