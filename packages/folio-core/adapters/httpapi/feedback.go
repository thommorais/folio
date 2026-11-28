package httpapi

import (
	"net/http"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/domain"
)

type anchorBody struct {
	XPath       string `json:"xpath"`
	OffsetRatio struct {
		X float64 `json:"x"`
		Y float64 `json:"y"`
	} `json:"offsetRatio"`
	Page string `json:"page"`
}

func (a anchorBody) domain() domain.FeedbackAnchor {
	return domain.FeedbackAnchor{XPath: a.XPath, OffsetX: a.OffsetRatio.X, OffsetY: a.OffsetRatio.Y, Page: a.Page}
}

func anchorOf(a domain.FeedbackAnchor) anchorBody {
	body := anchorBody{XPath: a.XPath, Page: a.Page}
	body.OffsetRatio.X = a.OffsetX
	body.OffsetRatio.Y = a.OffsetY
	return body
}

type feedbackItemBody struct {
	ID        string `json:"id"`
	Content   string `json:"content"`
	Timestamp int64  `json:"timestamp"`
}

type feedbackItemView struct {
	ID        string `json:"id"`
	Author    string `json:"author"`
	Content   string `json:"content"`
	Timestamp int64  `json:"timestamp"`
	UpdatedAt int64  `json:"updatedAt,omitempty"`
}

type correctionView struct {
	feedbackItemView
	Status string `json:"status"`
}

type threadView struct {
	ID        string             `json:"id"`
	Host      string             `json:"host"`
	Anchor    anchorBody         `json:"anchor"`
	Messages  []feedbackItemView `json:"messages"`
	Resolved  bool               `json:"resolved"`
	Status    string             `json:"status"`
	IssueID   string             `json:"issueId,omitempty"`
	Author    string             `json:"author"`
	CreatedAt int64              `json:"createdAt"`
}

type docView struct {
	ID          string           `json:"id"`
	Host        string           `json:"host"`
	Anchor      anchorBody       `json:"anchor"`
	Author      string           `json:"author"`
	Content     string           `json:"content"`
	Corrections []correctionView `json:"corrections"`
	Status      string           `json:"status"`
	IssueID     string           `json:"issueId,omitempty"`
	CreatedAt   int64            `json:"createdAt"`
}

func toMessageView(m domain.FeedbackMessage) feedbackItemView {
	return feedbackItemView{ID: m.WidgetID, Author: string(m.Author), Content: m.Content, Timestamp: m.CreatedMs, UpdatedAt: m.UpdatedMs}
}

func toCorrectionView(c domain.FeedbackCorrection) correctionView {
	return correctionView{
		feedbackItemView: feedbackItemView{ID: c.WidgetID, Author: string(c.Author), Content: c.Content, Timestamp: c.CreatedMs, UpdatedAt: c.UpdatedMs},
		Status:           string(c.Status),
	}
}

func toThreadView(t domain.FeedbackThread) threadView {
	messages := make([]feedbackItemView, 0, len(t.Messages))
	for _, m := range t.Messages {
		messages = append(messages, toMessageView(m))
	}
	return threadView{
		ID: t.WidgetID, Host: t.Host, Anchor: anchorOf(t.Anchor), Messages: messages,
		Resolved: t.Status == domain.FeedbackResolved, Status: string(t.Status), IssueID: string(t.IssueID),
		Author: string(t.Author), CreatedAt: t.CreatedMs,
	}
}

func toDocView(d domain.FeedbackDoc) docView {
	corrections := make([]correctionView, 0, len(d.Corrections))
	for _, c := range d.Corrections {
		corrections = append(corrections, toCorrectionView(c))
	}
	return docView{
		ID: d.WidgetID, Host: d.Host, Anchor: anchorOf(d.Anchor), Author: string(d.Author), Content: d.Content,
		Corrections: corrections, Status: string(d.Status), IssueID: string(d.IssueID), CreatedAt: d.CreatedMs,
	}
}

func feedbackPageJSON(e *core.RequestEvent, page domain.FeedbackPage) error {
	threads := make([]threadView, 0, len(page.Threads))
	for _, t := range page.Threads {
		threads = append(threads, toThreadView(t))
	}
	docs := make([]docView, 0, len(page.Docs))
	for _, d := range page.Docs {
		docs = append(docs, toDocView(d))
	}
	return e.JSON(http.StatusOK, map[string]any{"threads": threads, "docs": docs})
}

func (h *Handler) loadFeedback(e *core.RequestEvent) error {
	q := e.Request.URL.Query()
	page, err := h.feedback.LoadFeedback(e.Request.Context(), actorOf(e), q.Get("host"), q.Get("page"))
	if err != nil {
		return fail(e, err)
	}
	return feedbackPageJSON(e, page)
}

type widgetMemberView struct {
	ID   string `json:"id"`
	Name string `json:"name"`
}

func (h *Handler) listFeedbackMembers(e *core.RequestEvent) error {
	members, err := h.feedback.ListFeedbackMembers(e.Request.Context(), actorOf(e), e.Request.URL.Query().Get("host"))
	if err != nil {
		return fail(e, err)
	}
	views := make([]widgetMemberView, 0, len(members))
	for _, m := range members {
		name := m.Name
		if name == "" {
			name = m.Email
		}
		views = append(views, widgetMemberView{ID: string(m.UserID), Name: name})
	}
	return e.JSON(http.StatusOK, map[string]any{"members": views})
}

func (h *Handler) listProjectFeedback(e *core.RequestEvent) error {
	project, err := h.resolveProject(e)
	if err != nil {
		return fail(e, err)
	}
	page, err := h.feedback.ListProjectFeedback(e.Request.Context(), actorOf(e), project, queryBool(e, "dismissed"))
	if err != nil {
		return fail(e, err)
	}
	return feedbackPageJSON(e, page)
}

func (h *Handler) dismissFeedbackThread(e *core.RequestEvent) error {
	thread, err := h.feedback.DismissFeedbackThread(e.Request.Context(), actorOf(e), e.Request.PathValue("thread"))
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusOK, toThreadView(thread))
}

func (h *Handler) dismissFeedbackDoc(e *core.RequestEvent) error {
	doc, err := h.feedback.DismissFeedbackDoc(e.Request.Context(), actorOf(e), e.Request.PathValue("doc"))
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusOK, toDocView(doc))
}

func (h *Handler) ticketFromFeedbackThread(e *core.RequestEvent) error {
	issue, err := h.feedback.CreateTicketFromThread(e.Request.Context(), actorOf(e), e.Request.PathValue("thread"))
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toIssueView(issue))
}

func (h *Handler) ticketFromFeedbackDoc(e *core.RequestEvent) error {
	issue, err := h.feedback.CreateTicketFromDoc(e.Request.Context(), actorOf(e), e.Request.PathValue("doc"))
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toIssueView(issue))
}

type createThreadBody struct {
	ID        string             `json:"id"`
	Host      string             `json:"host"`
	Anchor    anchorBody         `json:"anchor"`
	CreatedAt int64              `json:"createdAt"`
	Messages  []feedbackItemBody `json:"messages"`
}

func (h *Handler) createFeedbackThread(e *core.RequestEvent) error {
	var body createThreadBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	messages := make([]domain.FeedbackMessage, 0, len(body.Messages))
	for _, m := range body.Messages {
		messages = append(messages, domain.FeedbackMessage{WidgetID: m.ID, Content: m.Content, CreatedMs: m.Timestamp})
	}
	thread, err := h.feedback.CreateFeedbackThread(e.Request.Context(), actorOf(e), domain.FeedbackThread{
		WidgetID: body.ID, Host: body.Host, Anchor: body.Anchor.domain(), CreatedMs: body.CreatedAt, Messages: messages,
	})
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toThreadView(thread))
}

type updateThreadBody struct {
	Resolved *bool       `json:"resolved"`
	Anchor   *anchorBody `json:"anchor"`
}

func (h *Handler) updateFeedbackThread(e *core.RequestEvent) error {
	var body updateThreadBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	if body.Resolved == nil && body.Anchor == nil {
		return e.BadRequestError("give resolved or anchor", nil)
	}
	ctx, actor, id := e.Request.Context(), actorOf(e), e.Request.PathValue("thread")
	var thread domain.FeedbackThread
	var err error
	if body.Anchor != nil {
		if thread, err = h.feedback.MoveFeedbackThread(ctx, actor, id, body.Anchor.domain()); err != nil {
			return fail(e, err)
		}
	}
	if body.Resolved != nil {
		if thread, err = h.feedback.SetFeedbackThreadResolved(ctx, actor, id, *body.Resolved); err != nil {
			return fail(e, err)
		}
	}
	return e.JSON(http.StatusOK, toThreadView(thread))
}

func (h *Handler) deleteFeedbackThread(e *core.RequestEvent) error {
	if err := h.feedback.DeleteFeedbackThread(e.Request.Context(), actorOf(e), e.Request.PathValue("thread")); err != nil {
		return fail(e, err)
	}
	return e.NoContent(http.StatusNoContent)
}

func (h *Handler) addFeedbackMessage(e *core.RequestEvent) error {
	var body feedbackItemBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	m, err := h.feedback.AddFeedbackMessage(e.Request.Context(), actorOf(e), e.Request.PathValue("thread"),
		domain.FeedbackMessage{WidgetID: body.ID, Content: body.Content, CreatedMs: body.Timestamp})
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toMessageView(m))
}

func (h *Handler) deleteFeedbackMessage(e *core.RequestEvent) error {
	if err := h.feedback.DeleteFeedbackMessage(e.Request.Context(), actorOf(e), e.Request.PathValue("thread"), e.Request.PathValue("message")); err != nil {
		return fail(e, err)
	}
	return e.NoContent(http.StatusNoContent)
}

type createDocBody struct {
	ID        string     `json:"id"`
	Host      string     `json:"host"`
	Anchor    anchorBody `json:"anchor"`
	Content   string     `json:"content"`
	CreatedAt int64      `json:"createdAt"`
}

func (h *Handler) createFeedbackDoc(e *core.RequestEvent) error {
	var body createDocBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	doc, err := h.feedback.CreateFeedbackDoc(e.Request.Context(), actorOf(e), domain.FeedbackDoc{
		WidgetID: body.ID, Host: body.Host, Anchor: body.Anchor.domain(), Content: body.Content, CreatedMs: body.CreatedAt,
	})
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toDocView(doc))
}

type updateDocBody struct {
	Anchor *anchorBody `json:"anchor"`
}

func (h *Handler) updateFeedbackDoc(e *core.RequestEvent) error {
	var body updateDocBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	if body.Anchor == nil {
		return e.BadRequestError("give anchor", nil)
	}
	doc, err := h.feedback.MoveFeedbackDoc(e.Request.Context(), actorOf(e), e.Request.PathValue("doc"), body.Anchor.domain())
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusOK, toDocView(doc))
}

func (h *Handler) deleteFeedbackDoc(e *core.RequestEvent) error {
	if err := h.feedback.DeleteFeedbackDoc(e.Request.Context(), actorOf(e), e.Request.PathValue("doc")); err != nil {
		return fail(e, err)
	}
	return e.NoContent(http.StatusNoContent)
}

func (h *Handler) addFeedbackCorrection(e *core.RequestEvent) error {
	var body feedbackItemBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	c, err := h.feedback.AddFeedbackCorrection(e.Request.Context(), actorOf(e), e.Request.PathValue("doc"),
		domain.FeedbackCorrection{WidgetID: body.ID, Content: body.Content, CreatedMs: body.Timestamp})
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toCorrectionView(c))
}

type correctionStatusBody struct {
	Status string `json:"status"`
}

func (h *Handler) setFeedbackCorrectionStatus(e *core.RequestEvent) error {
	var body correctionStatusBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	c, err := h.feedback.SetFeedbackCorrectionStatus(e.Request.Context(), actorOf(e), e.Request.PathValue("doc"), e.Request.PathValue("correction"),
		domain.CorrectionStatus(body.Status))
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusOK, toCorrectionView(c))
}

func (h *Handler) deleteFeedbackCorrection(e *core.RequestEvent) error {
	if err := h.feedback.DeleteFeedbackCorrection(e.Request.Context(), actorOf(e), e.Request.PathValue("doc"), e.Request.PathValue("correction")); err != nil {
		return fail(e, err)
	}
	return e.NoContent(http.StatusNoContent)
}

type siteView struct {
	ID        string `json:"id"`
	ProjectID string `json:"project_id"`
	Host      string `json:"host"`
}

func toSiteView(s domain.ProjectSite) siteView {
	return siteView{ID: string(s.ID), ProjectID: string(s.ProjectID), Host: s.Host}
}

func (h *Handler) listProjectSites(e *core.RequestEvent) error {
	project, err := h.resolveProject(e)
	if err != nil {
		return fail(e, err)
	}
	sites, err := h.feedback.ListProjectSites(e.Request.Context(), actorOf(e), project)
	if err != nil {
		return fail(e, err)
	}
	views := make([]siteView, 0, len(sites))
	for _, s := range sites {
		views = append(views, toSiteView(s))
	}
	return e.JSON(http.StatusOK, map[string]any{"sites": views})
}

type siteBody struct {
	Host string `json:"host"`
}

func (h *Handler) addProjectSite(e *core.RequestEvent) error {
	var body siteBody
	if err := e.BindBody(&body); err != nil {
		return e.BadRequestError("invalid request body", err)
	}
	project, err := h.resolveProject(e)
	if err != nil {
		return fail(e, err)
	}
	site, err := h.feedback.AddProjectSite(e.Request.Context(), actorOf(e), project, body.Host)
	if err != nil {
		return fail(e, err)
	}
	return e.JSON(http.StatusCreated, toSiteView(site))
}

func (h *Handler) removeProjectSite(e *core.RequestEvent) error {
	project, err := h.resolveProject(e)
	if err != nil {
		return fail(e, err)
	}
	if err := h.feedback.RemoveProjectSite(e.Request.Context(), actorOf(e), project, e.Request.PathValue("host")); err != nil {
		return fail(e, err)
	}
	return e.NoContent(http.StatusNoContent)
}
