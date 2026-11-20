package httpapi

import (
	"errors"
	"net/http"
	"strconv"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

type decisionView struct {
	ID           string                 `json:"id"`
	ProjectID    string                 `json:"project_id"`
	Number       int                    `json:"number"`
	Ref          string                 `json:"ref"`
	Slug         string                 `json:"slug"`
	Status       string                 `json:"status"`
	Version      int                    `json:"version"`
	Content      domain.DecisionContent `json:"content"`
	IssueID      string                 `json:"issue_id,omitempty"`
	InterviewID  string                 `json:"interview_id,omitempty"`
	QuestionID   string                 `json:"question_id,omitempty"`
	Supersedes   string                 `json:"supersedes,omitempty"`
	SupersededBy string                 `json:"superseded_by,omitempty"`
	DecidedAt    string                 `json:"decided_at,omitempty"`
	CreatedBy    string                 `json:"created_by,omitempty"`
	CreatedAt    string                 `json:"created_at"`
	UpdatedAt    string                 `json:"updated_at"`
}

func toDecisionView(d domain.Decision) decisionView {
	out := decisionView{
		ID: string(d.ID), ProjectID: string(d.ProjectID), Number: d.Number, Ref: rules.DecisionRef(d.Number),
		Slug: d.Slug, Status: string(d.Status), Version: d.Version, Content: d.Content,
		IssueID: string(d.IssueID), InterviewID: string(d.InterviewID), QuestionID: d.QuestionID,
		Supersedes: string(d.Supersedes), SupersededBy: string(d.SupersededBy), CreatedBy: string(d.CreatedBy),
		CreatedAt: rfc3339(d.CreatedAt), UpdatedAt: rfc3339(d.UpdatedAt),
	}
	if d.DecidedAt != nil {
		out.DecidedAt = rfc3339(*d.DecidedAt)
	}
	return out
}

type decisionVersionView struct {
	Version int                    `json:"version"`
	Status  string                 `json:"status"`
	Content domain.DecisionContent `json:"content"`
	Author  string                 `json:"author,omitempty"`
	At      string                 `json:"at"`
}

func decisionNumber(e *core.RequestEvent) (int, error) {
	n, err := strconv.Atoi(e.Request.PathValue("number"))
	if err != nil || n < 1 {
		return 0, domain.Invalid("number", "must be a positive whole number")
	}
	return n, nil
}

func failDecision(e *core.RequestEvent, err error) error {
	if errors.Is(err, domain.ErrConflict) {
		return e.Error(http.StatusConflict, err.Error(), nil)
	}
	return fail(e, err)
}

func (h *Handler) decisionTarget(e *core.RequestEvent) (domain.ProjectID, int, error) {
	project, err := h.resolveProject(e)
	if err != nil {
		return "", 0, err
	}
	n, err := decisionNumber(e)
	return project, n, err
}

func (h *Handler) listDecisions(e *core.RequestEvent) error {
	project, err := h.resolveProject(e)
	if err != nil {
		return fail(e, err)
	}
	q := e.Request.URL.Query()
	list, err := h.decisions.ListDecisions(e.Request.Context(), actorOf(e), project, domain.DecisionFilter{
		Status:      domain.DecisionStatus(q.Get("status")),
		InterviewID: domain.InterviewID(q.Get("interview")),
		Search:      q.Get("q"),
		Limit:       queryInt(e, "limit"),
		Offset:      queryInt(e, "offset"),
	})
	if err != nil {
		return fail(e, err)
	}
	out := make([]decisionView, 0, len(list))
	for _, d := range list {
		out = append(out, toDecisionView(d))
	}
	return e.JSON(http.StatusOK, map[string]any{"decisions": out})
}

func (h *Handler) getDecision(e *core.RequestEvent) error {
	project, n, err := h.decisionTarget(e)
	if err != nil {
		return fail(e, err)
	}
	d, err := h.decisions.GetDecision(e.Request.Context(), actorOf(e), project, n)
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusOK, toDecisionView(d))
}

func (h *Handler) decisionVersions(e *core.RequestEvent) error {
	project, n, err := h.decisionTarget(e)
	if err != nil {
		return fail(e, err)
	}
	versions, err := h.decisions.DecisionHistory(e.Request.Context(), actorOf(e), project, n)
	if err != nil {
		return fail(e, err)
	}
	out := make([]decisionVersionView, 0, len(versions))
	for _, v := range versions {
		out = append(out, decisionVersionView{
			Version: v.Version, Status: string(v.Status), Content: v.Content, Author: string(v.Author), At: rfc3339(v.CreatedAt),
		})
	}
	return e.JSON(http.StatusOK, map[string]any{"versions": out})
}

func (h *Handler) reviseDecision(e *core.RequestEvent) error {
	project, n, err := h.decisionTarget(e)
	if err != nil {
		return fail(e, err)
	}
	var body struct {
		Content *domain.DecisionContent `json:"content"`
	}
	if err := e.BindBody(&body); err != nil || body.Content == nil {
		return fail(e, domain.Invalid("content", "is required"))
	}
	d, err := h.decisions.ReviseDecision(e.Request.Context(), actorOf(e), project, n, *body.Content)
	if err != nil {
		return failDecision(e, err)
	}
	return e.JSON(http.StatusOK, toDecisionView(d))
}

func (h *Handler) decideDecision(e *core.RequestEvent) error {
	project, n, err := h.decisionTarget(e)
	if err != nil {
		return fail(e, err)
	}
	var body struct {
		Status string `json:"status"`
	}
	if err := e.BindBody(&body); err != nil {
		return fail(e, domain.Invalid("body", "is not valid JSON"))
	}
	d, err := h.decisions.DecideDecision(e.Request.Context(), actorOf(e), project, n, domain.DecisionStatus(body.Status))
	if err != nil {
		return failDecision(e, err)
	}
	return e.JSON(http.StatusOK, toDecisionView(d))
}

func (h *Handler) supersedeDecision(e *core.RequestEvent) error {
	project, n, err := h.decisionTarget(e)
	if err != nil {
		return fail(e, err)
	}
	d, err := h.decisions.SupersedeDecision(e.Request.Context(), actorOf(e), project, n)
	if err != nil {
		return failDecision(e, err)
	}
	return e.JSON(http.StatusCreated, toDecisionView(d))
}
