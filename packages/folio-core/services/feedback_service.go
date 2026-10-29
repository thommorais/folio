package services

import (
	"context"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
	"folio/folio-core/ports"
)

type FeedbackService struct {
	repo   ports.FeedbackRepository
	sites  ports.ProjectSiteRepository
	issues ports.IssueUseCase
	guard  ports.Guard
	clock  ports.Clock
	ids    ports.IDGenerator
	log    ports.Logger
}

var _ ports.FeedbackUseCase = (*FeedbackService)(nil)

func NewFeedbackService(repo ports.FeedbackRepository, sites ports.ProjectSiteRepository, issues ports.IssueUseCase, guard ports.Guard, clock ports.Clock, ids ports.IDGenerator, log ports.Logger) *FeedbackService {
	return &FeedbackService{repo: repo, sites: sites, issues: issues, guard: guard, clock: clock, ids: ids, log: log}
}

func (s *FeedbackService) site(ctx context.Context, actor ports.Actor, host string) (domain.ProjectSite, error) {
	site, _, err := s.siteProject(ctx, actor, host)
	return site, err
}

func (s *FeedbackService) siteProject(ctx context.Context, actor ports.Actor, host string) (domain.ProjectSite, domain.Project, error) {
	normalized := rules.NormalizeHost(host)
	if normalized == "" {
		return domain.ProjectSite{}, domain.Project{}, domain.Invalid("host", "is required")
	}
	site, err := s.sites.ByHost(ctx, normalized)
	if notFound(err) {
		return domain.ProjectSite{}, domain.Project{}, domain.Invalid("host", "is not registered to a project")
	}
	if err != nil {
		return domain.ProjectSite{}, domain.Project{}, err
	}
	project, err := s.guard.EnsureRead(ctx, actor, site.ProjectID)
	if err != nil {
		return domain.ProjectSite{}, domain.Project{}, err
	}
	return site, project, nil
}

func (s *FeedbackService) ListFeedbackMembers(ctx context.Context, actor ports.Actor, host string) ([]domain.Member, error) {
	_, project, err := s.siteProject(ctx, actor, host)
	if err != nil {
		return nil, err
	}
	return project.Members, nil
}

func (s *FeedbackService) thread(ctx context.Context, actor ports.Actor, widgetID string) (domain.FeedbackThread, error) {
	thread, err := s.repo.ThreadByWidgetID(ctx, widgetID)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	if _, err := s.guard.EnsureRead(ctx, actor, thread.ProjectID); err != nil {
		return domain.FeedbackThread{}, err
	}
	return thread, nil
}

func (s *FeedbackService) LoadFeedback(ctx context.Context, actor ports.Actor, host, page string) (domain.FeedbackPage, error) {
	site, err := s.site(ctx, actor, host)
	if err != nil {
		return domain.FeedbackPage{}, err
	}
	threads, err := s.repo.ListThreads(ctx, site.ProjectID, site.Host, page)
	if err != nil {
		return domain.FeedbackPage{}, err
	}
	docs, err := s.repo.ListDocs(ctx, site.ProjectID, site.Host, page)
	if err != nil {
		return domain.FeedbackPage{}, err
	}
	return domain.FeedbackPage{Threads: threads, Docs: docs}, nil
}

func (s *FeedbackService) CreateFeedbackThread(ctx context.Context, actor ports.Actor, t domain.FeedbackThread) (domain.FeedbackThread, error) {
	site, err := s.site(ctx, actor, t.Host)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	t.ID = domain.FeedbackThreadID(s.ids.NewID())
	t.ProjectID = site.ProjectID
	t.Host = site.Host
	t.Author = actor.UserID
	t.Status = domain.FeedbackOpen
	t.IssueID = ""
	if t.CreatedMs == 0 && len(t.Messages) > 0 {
		t.CreatedMs = t.Messages[0].CreatedMs
	}
	messages := make([]domain.FeedbackMessage, len(t.Messages))
	for i, m := range t.Messages {
		messages[i] = s.stamp(actor, t, m)
	}
	t.Messages = messages
	if err := rules.ValidateFeedbackThread(t); err != nil {
		return domain.FeedbackThread{}, err
	}
	created, err := s.repo.CreateThread(ctx, t)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	s.log.Info("feedback thread created", map[string]any{"project_id": created.ProjectID, "thread_id": created.ID})
	return created, nil
}

func (s *FeedbackService) stamp(actor ports.Actor, t domain.FeedbackThread, m domain.FeedbackMessage) domain.FeedbackMessage {
	m.ID = domain.FeedbackMessageID(s.ids.NewID())
	m.ProjectID = t.ProjectID
	m.ThreadID = t.ID
	m.Author = actor.UserID
	return m
}

func (s *FeedbackService) SetFeedbackThreadResolved(ctx context.Context, actor ports.Actor, widgetID string, resolved bool) (domain.FeedbackThread, error) {
	thread, err := s.thread(ctx, actor, widgetID)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	thread.Status = rules.ResolveFeedback(resolved)
	thread.UpdatedMs = s.clock.Now().UnixMilli()
	return s.repo.UpdateThread(ctx, thread)
}

func (s *FeedbackService) MoveFeedbackThread(ctx context.Context, actor ports.Actor, widgetID string, anchor domain.FeedbackAnchor) (domain.FeedbackThread, error) {
	thread, err := s.thread(ctx, actor, widgetID)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	thread.Anchor = anchor
	if err := rules.ValidateFeedbackThread(thread); err != nil {
		return domain.FeedbackThread{}, err
	}
	thread.UpdatedMs = s.clock.Now().UnixMilli()
	return s.repo.UpdateThread(ctx, thread)
}

func (s *FeedbackService) DeleteFeedbackThread(ctx context.Context, actor ports.Actor, widgetID string) error {
	thread, err := s.thread(ctx, actor, widgetID)
	if err != nil {
		return err
	}
	return s.repo.DeleteThread(ctx, thread.ID)
}

func (s *FeedbackService) AddFeedbackMessage(ctx context.Context, actor ports.Actor, threadWidgetID string, m domain.FeedbackMessage) (domain.FeedbackMessage, error) {
	thread, err := s.thread(ctx, actor, threadWidgetID)
	if err != nil {
		return domain.FeedbackMessage{}, err
	}
	m = s.stamp(actor, thread, m)
	if err := rules.ValidateFeedbackMessage(m); err != nil {
		return domain.FeedbackMessage{}, err
	}
	return s.repo.AddMessage(ctx, m)
}

func (s *FeedbackService) DeleteFeedbackMessage(ctx context.Context, actor ports.Actor, threadWidgetID, messageWidgetID string) error {
	thread, err := s.thread(ctx, actor, threadWidgetID)
	if err != nil {
		return err
	}
	for _, m := range thread.Messages {
		if m.WidgetID == messageWidgetID {
			return s.repo.DeleteMessage(ctx, m.ID)
		}
	}
	return domain.ErrNotFound
}

func (s *FeedbackService) doc(ctx context.Context, actor ports.Actor, widgetID string) (domain.FeedbackDoc, error) {
	doc, err := s.repo.DocByWidgetID(ctx, widgetID)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	if _, err := s.guard.EnsureRead(ctx, actor, doc.ProjectID); err != nil {
		return domain.FeedbackDoc{}, err
	}
	return doc, nil
}

func (s *FeedbackService) CreateFeedbackDoc(ctx context.Context, actor ports.Actor, d domain.FeedbackDoc) (domain.FeedbackDoc, error) {
	site, err := s.site(ctx, actor, d.Host)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	d.ID = domain.FeedbackDocID(s.ids.NewID())
	d.ProjectID = site.ProjectID
	d.Host = site.Host
	d.Author = actor.UserID
	d.Status = domain.FeedbackOpen
	d.IssueID = ""
	d.Corrections = nil
	if err := rules.ValidateFeedbackDoc(d); err != nil {
		return domain.FeedbackDoc{}, err
	}
	created, err := s.repo.CreateDoc(ctx, d)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	s.log.Info("feedback doc created", map[string]any{"project_id": created.ProjectID, "doc_id": created.ID})
	return created, nil
}

func (s *FeedbackService) MoveFeedbackDoc(ctx context.Context, actor ports.Actor, widgetID string, anchor domain.FeedbackAnchor) (domain.FeedbackDoc, error) {
	doc, err := s.doc(ctx, actor, widgetID)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	doc.Anchor = anchor
	if err := rules.ValidateFeedbackDoc(doc); err != nil {
		return domain.FeedbackDoc{}, err
	}
	doc.UpdatedMs = s.clock.Now().UnixMilli()
	return s.repo.UpdateDoc(ctx, doc)
}

func (s *FeedbackService) DeleteFeedbackDoc(ctx context.Context, actor ports.Actor, widgetID string) error {
	doc, err := s.doc(ctx, actor, widgetID)
	if err != nil {
		return err
	}
	return s.repo.DeleteDoc(ctx, doc.ID)
}

func (s *FeedbackService) AddFeedbackCorrection(ctx context.Context, actor ports.Actor, docWidgetID string, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error) {
	doc, err := s.doc(ctx, actor, docWidgetID)
	if err != nil {
		return domain.FeedbackCorrection{}, err
	}
	c.ID = domain.FeedbackCorrectionID(s.ids.NewID())
	c.ProjectID = doc.ProjectID
	c.DocID = doc.ID
	c.Author = actor.UserID
	c.Status = domain.CorrectionPending
	if err := rules.ValidateFeedbackCorrection(c); err != nil {
		return domain.FeedbackCorrection{}, err
	}
	return s.repo.AddCorrection(ctx, c)
}

func (s *FeedbackService) correction(ctx context.Context, actor ports.Actor, docWidgetID, correctionWidgetID string) (domain.FeedbackCorrection, error) {
	doc, err := s.doc(ctx, actor, docWidgetID)
	if err != nil {
		return domain.FeedbackCorrection{}, err
	}
	for _, c := range doc.Corrections {
		if c.WidgetID == correctionWidgetID {
			return c, nil
		}
	}
	return domain.FeedbackCorrection{}, domain.ErrNotFound
}

func (s *FeedbackService) SetFeedbackCorrectionStatus(ctx context.Context, actor ports.Actor, docWidgetID, correctionWidgetID string, status domain.CorrectionStatus) (domain.FeedbackCorrection, error) {
	c, err := s.correction(ctx, actor, docWidgetID, correctionWidgetID)
	if err != nil {
		return domain.FeedbackCorrection{}, err
	}
	c.Status = status
	if err := rules.ValidateFeedbackCorrection(c); err != nil {
		return domain.FeedbackCorrection{}, err
	}
	c.UpdatedMs = s.clock.Now().UnixMilli()
	return s.repo.UpdateCorrection(ctx, c)
}

func (s *FeedbackService) DeleteFeedbackCorrection(ctx context.Context, actor ports.Actor, docWidgetID, correctionWidgetID string) error {
	c, err := s.correction(ctx, actor, docWidgetID, correctionWidgetID)
	if err != nil {
		return err
	}
	return s.repo.DeleteCorrection(ctx, c.ID)
}

func (s *FeedbackService) ListProjectSites(ctx context.Context, actor ports.Actor, project domain.ProjectID) ([]domain.ProjectSite, error) {
	if _, err := s.guard.EnsureRead(ctx, actor, project); err != nil {
		return nil, err
	}
	return s.sites.ListByProject(ctx, project)
}

func (s *FeedbackService) AddProjectSite(ctx context.Context, actor ports.Actor, project domain.ProjectID, host string) (domain.ProjectSite, error) {
	if _, err := s.guard.EnsureAdmin(ctx, actor, project); err != nil {
		return domain.ProjectSite{}, err
	}
	normalized := rules.NormalizeHost(host)
	if err := rules.ValidateHost(normalized); err != nil {
		return domain.ProjectSite{}, err
	}
	if _, err := s.sites.ByHost(ctx, normalized); err == nil {
		return domain.ProjectSite{}, domain.ErrConflict
	} else if !notFound(err) {
		return domain.ProjectSite{}, err
	}
	site, err := s.sites.Create(ctx, domain.ProjectSite{ID: domain.ProjectSiteID(s.ids.NewID()), ProjectID: project, Host: normalized})
	if err != nil {
		return domain.ProjectSite{}, err
	}
	s.log.Info("project site added", map[string]any{"project_id": project, "host": normalized})
	return site, nil
}

func (s *FeedbackService) RemoveProjectSite(ctx context.Context, actor ports.Actor, project domain.ProjectID, host string) error {
	if _, err := s.guard.EnsureAdmin(ctx, actor, project); err != nil {
		return err
	}
	site, err := s.sites.ByHost(ctx, rules.NormalizeHost(host))
	if err != nil {
		return err
	}
	if site.ProjectID != project {
		return domain.ErrNotFound
	}
	return s.sites.Delete(ctx, site.ID)
}

func (s *FeedbackService) ListProjectFeedback(ctx context.Context, actor ports.Actor, project domain.ProjectID, includeDismissed bool) (domain.FeedbackPage, error) {
	if _, err := s.guard.EnsureRead(ctx, actor, project); err != nil {
		return domain.FeedbackPage{}, err
	}
	threads, err := s.repo.ListProjectThreads(ctx, project, includeDismissed)
	if err != nil {
		return domain.FeedbackPage{}, err
	}
	docs, err := s.repo.ListProjectDocs(ctx, project, includeDismissed)
	if err != nil {
		return domain.FeedbackPage{}, err
	}
	return domain.FeedbackPage{Threads: threads, Docs: docs}, nil
}

func (s *FeedbackService) writableThread(ctx context.Context, actor ports.Actor, widgetID string) (domain.FeedbackThread, error) {
	thread, err := s.repo.ThreadByWidgetID(ctx, widgetID)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, thread.ProjectID); err != nil {
		return domain.FeedbackThread{}, err
	}
	return thread, nil
}

func (s *FeedbackService) writableDoc(ctx context.Context, actor ports.Actor, widgetID string) (domain.FeedbackDoc, error) {
	doc, err := s.repo.DocByWidgetID(ctx, widgetID)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, doc.ProjectID); err != nil {
		return domain.FeedbackDoc{}, err
	}
	return doc, nil
}

func (s *FeedbackService) DismissFeedbackThread(ctx context.Context, actor ports.Actor, widgetID string) (domain.FeedbackThread, error) {
	thread, err := s.writableThread(ctx, actor, widgetID)
	if err != nil {
		return domain.FeedbackThread{}, err
	}
	thread.Status = domain.FeedbackDismissed
	thread.UpdatedMs = s.clock.Now().UnixMilli()
	return s.repo.UpdateThread(ctx, thread)
}

func (s *FeedbackService) DismissFeedbackDoc(ctx context.Context, actor ports.Actor, widgetID string) (domain.FeedbackDoc, error) {
	doc, err := s.writableDoc(ctx, actor, widgetID)
	if err != nil {
		return domain.FeedbackDoc{}, err
	}
	doc.Status = domain.FeedbackDismissed
	doc.UpdatedMs = s.clock.Now().UnixMilli()
	return s.repo.UpdateDoc(ctx, doc)
}

func (s *FeedbackService) CreateTicketFromThread(ctx context.Context, actor ports.Actor, widgetID string) (domain.Issue, error) {
	thread, err := s.writableThread(ctx, actor, widgetID)
	if err != nil {
		return domain.Issue{}, err
	}
	if thread.IssueID != "" {
		return domain.Issue{}, domain.ErrConflict
	}
	title, body := rules.FeedbackThreadTicket(thread)
	issue, err := s.issues.CreateIssue(ctx, actor, ports.CreateIssueInput{ProjectID: thread.ProjectID, Kind: domain.IssueTicket, Title: title, Body: body})
	if err != nil {
		return domain.Issue{}, err
	}
	thread.IssueID = issue.ID
	thread.UpdatedMs = s.clock.Now().UnixMilli()
	if _, err := s.repo.UpdateThread(ctx, thread); err != nil {
		s.log.Error("feedback ticket not linked", map[string]any{"thread_id": thread.ID, "issue_id": issue.ID, "error": err.Error()})
		return domain.Issue{}, err
	}
	return issue, nil
}

func (s *FeedbackService) CreateTicketFromDoc(ctx context.Context, actor ports.Actor, widgetID string) (domain.Issue, error) {
	doc, err := s.writableDoc(ctx, actor, widgetID)
	if err != nil {
		return domain.Issue{}, err
	}
	if doc.IssueID != "" {
		return domain.Issue{}, domain.ErrConflict
	}
	title, body := rules.FeedbackDocTicket(doc)
	issue, err := s.issues.CreateIssue(ctx, actor, ports.CreateIssueInput{ProjectID: doc.ProjectID, Kind: domain.IssueTicket, Title: title, Body: body})
	if err != nil {
		return domain.Issue{}, err
	}
	doc.IssueID = issue.ID
	doc.UpdatedMs = s.clock.Now().UnixMilli()
	if _, err := s.repo.UpdateDoc(ctx, doc); err != nil {
		s.log.Error("feedback ticket not linked", map[string]any{"doc_id": doc.ID, "issue_id": issue.ID, "error": err.Error()})
		return domain.Issue{}, err
	}
	return issue, nil
}
