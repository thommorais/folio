package ports

import (
	"context"

	"folio/folio-core/domain"
)

type ProjectUseCase interface {
	ListProjects(ctx context.Context, actor Actor, includeArchived bool) ([]domain.Project, error)
	GetProject(ctx context.Context, actor Actor, ref string) (domain.Project, error)
	CreateProject(ctx context.Context, actor Actor, in CreateProjectInput) (domain.Project, error)
	UpdateProject(ctx context.Context, actor Actor, id domain.ProjectID, in UpdateProjectInput) (domain.Project, error)
	DeleteProject(ctx context.Context, actor Actor, id domain.ProjectID) error

	AddMember(ctx context.Context, actor Actor, id domain.ProjectID, email string, role domain.Role) (domain.Project, error)
	RemoveMember(ctx context.Context, actor Actor, id domain.ProjectID, user domain.UserID) (domain.Project, error)
	SetMemberRole(ctx context.Context, actor Actor, id domain.ProjectID, user domain.UserID, role domain.Role) (domain.Project, error)
}

type ClientUseCase interface {
	ListClients(ctx context.Context, actor Actor) ([]domain.Client, error)
	UpdateClient(ctx context.Context, actor Actor, ref string, in UpdateClientInput) (domain.Client, error)
}

type UpdateClientInput struct {
	Slug  *string
	Name  *string
	Site  *string
	Logo  *string
	Descr *string
}

type DomainUseCase interface {
	ListDomains(ctx context.Context, actor Actor) ([]domain.Domain, error)
	CreateDomain(ctx context.Context, actor Actor, clientRef string, in CreateDomainInput) (domain.Domain, error)
	UpdateDomain(ctx context.Context, actor Actor, clientRef, domainRef string, in UpdateDomainInput) (domain.Domain, error)
}

type CreateDomainInput struct {
	Slug  string
	Name  string
	Descr string
}

type UpdateDomainInput struct {
	Slug  *string
	Name  *string
	Descr *string
}

type CreateProjectInput struct {
	DomainID domain.DomainID
	Slug     string
	Name     string
	Descr    string
}

type UpdateProjectInput struct {
	Name     *string
	Descr    *string
	Archived *bool
}

type PlanUseCase interface {
	ListPlans(ctx context.Context, actor Actor, project domain.ProjectID, statuses []domain.PlanStatus) ([]domain.Plan, error)
	GetPlan(ctx context.Context, actor Actor, id domain.PlanID) (domain.Plan, error)
	CreatePlan(ctx context.Context, actor Actor, in CreatePlanInput) (domain.Plan, error)
	UpdatePlan(ctx context.Context, actor Actor, id domain.PlanID, in UpdatePlanInput) (domain.Plan, error)
	DeletePlan(ctx context.Context, actor Actor, id domain.PlanID) error
}

type CreatePlanInput struct {
	ProjectID domain.ProjectID
	IssueID   domain.IssueID
	Title     string
	Goal      string
	Status    domain.PlanStatus
	Tags      []string
	Tickets   []CreateIssueInput
}

type UpdatePlanInput struct {
	IssueID *domain.IssueID
	Title   *string
	Goal    *string
	Status  *domain.PlanStatus
	Tags    *[]string
}

type IssueUseCase interface {
	ListIssues(ctx context.Context, actor Actor, project domain.ProjectID, f domain.IssueFilter) ([]domain.Issue, error)
	GetIssue(ctx context.Context, actor Actor, id domain.IssueID) (domain.Issue, error)
	GetIssueBySlug(ctx context.Context, actor Actor, project domain.ProjectID, slug string) (domain.Issue, error)
	CreateIssue(ctx context.Context, actor Actor, in CreateIssueInput) (domain.Issue, error)
	CreateIssues(ctx context.Context, actor Actor, project domain.ProjectID, in []CreateIssueInput) (BatchResult[domain.Issue], error)
	UpdateIssue(ctx context.Context, actor Actor, id domain.IssueID, in UpdateIssueInput) (domain.Issue, error)
	SetIssueStatus(ctx context.Context, actor Actor, id domain.IssueID, status domain.IssueStatus) (domain.Issue, error)
	DeleteIssue(ctx context.Context, actor Actor, id domain.IssueID) error

	LinkIssues(ctx context.Context, actor Actor, from, to domain.IssueID, kind domain.LinkKind) error
	UnlinkIssues(ctx context.Context, actor Actor, from, to domain.IssueID, kind domain.LinkKind) error

	Frontier(ctx context.Context, actor Actor, mapID domain.IssueID) ([]domain.Issue, error)
	GetIssueBrief(ctx context.Context, actor Actor, id domain.IssueID, in BriefOptions) (domain.IssueBrief, error)
	GetIssueBriefBySlug(ctx context.Context, actor Actor, project domain.ProjectID, slug string, in BriefOptions) (domain.IssueBrief, error)
	GetIssueResume(ctx context.Context, actor Actor, id domain.IssueID) (domain.IssueResume, error)
	GetIssueResumeBySlug(ctx context.Context, actor Actor, project domain.ProjectID, slug string) (domain.IssueResume, error)
}

type CreateIssueInput struct {
	ProjectID   domain.ProjectID
	Kind        domain.IssueKind
	ParentID    domain.IssueID
	PlanID      domain.PlanID
	Slug        string
	Title       string
	Body        string
	Status      domain.IssueStatus
	Priority    domain.Priority
	Size        domain.Size
	Assignee    domain.UserID
	Tags        []string
	DueDate     *string
	DependsOn   []domain.IssueID
	Wayfinder   domain.WayfinderType
	ExternalRef string
	Note        string
	Resolution  string
}

type UpdateIssueInput struct {
	Kind            *domain.IssueKind
	ParentID        *domain.IssueID
	PlanID          *domain.PlanID
	Slug            *string
	Title           *string
	Body            *string
	Status          *domain.IssueStatus
	Priority        *domain.Priority
	Size            *domain.Size
	Assignee        *domain.UserID
	Tags            *[]string
	Position        *int
	DueDate         *string
	DependsOn       *[]domain.IssueID
	Wayfinder       *domain.WayfinderType
	Resolution      *string
	ResolutionEntry *domain.EntryID
	ExternalRef     *string
	Note            *string
	Archived        *bool
}

type BriefOptions struct {
	RecentJournal int
}

type EntryUseCase interface {
	ListEntries(ctx context.Context, actor Actor, project domain.ProjectID, f domain.EntryFilter) ([]domain.Entry, error)
	GetEntry(ctx context.Context, actor Actor, id domain.EntryID) (domain.Entry, error)
	GetEntryBySlug(ctx context.Context, actor Actor, project domain.ProjectID, slug string) (domain.Entry, error)
	WriteEntry(ctx context.Context, actor Actor, in WriteEntryInput) (domain.Entry, error)
	UpdateEntry(ctx context.Context, actor Actor, id domain.EntryID, in UpdateEntryInput) (domain.Entry, error)
	AppendToEntry(ctx context.Context, actor Actor, id domain.EntryID, section string) (domain.Entry, error)
	DeleteEntry(ctx context.Context, actor Actor, id domain.EntryID) error
}

type WriteEntryInput struct {
	ProjectID   domain.ProjectID
	Kind        domain.EntryKind
	IssueID     domain.IssueID
	PlanID      domain.PlanID
	Slug        string
	Title       string
	Body        string
	Branch      string
	PR          string
	ExternalRef string
	Tags        []string
	Meta        map[string]any
}

type UpdateEntryInput struct {
	IssueID     *domain.IssueID
	PlanID      *domain.PlanID
	Slug        *string
	Title       *string
	Body        *string
	Branch      *string
	PR          *string
	ExternalRef *string
	Tags        *[]string
	Meta        *map[string]any
}

// BatchResult reports a partial success: what was written, and why the rest
// was not.
type BatchResult[T any] struct {
	Created []T
	Errors  []BatchError
}

type BatchError struct {
	Index  int
	Title  string
	Reason string
}

type SearchUseCase interface {
	Search(ctx context.Context, actor Actor, project domain.ProjectID, q domain.SearchQuery) ([]domain.SearchHit, error)
	// SearchAll spans every project the actor can read.
	SearchAll(ctx context.Context, actor Actor, q domain.SearchQuery) ([]domain.SearchHit, error)
}

type ShareUseCase interface {
	ShareIssue(ctx context.Context, actor Actor, issue domain.IssueID, label string) (domain.Share, error)
	SharePlan(ctx context.Context, actor Actor, plan domain.PlanID, label string) (domain.Share, error)
	ListShares(ctx context.Context, actor Actor, project domain.ProjectID) ([]domain.Share, error)
	RevokeShare(ctx context.Context, actor Actor, id domain.ShareID) error
	OpenShare(ctx context.Context, token string) (domain.SharedItem, error)
}

// KnowledgeUseCase is deliberately the one surface with no project in its
// signatures: a note is readable and writable by any authenticated user, and
// the optional project on it is a label rather than a permission.
type KnowledgeUseCase interface {
	ListKnowledge(ctx context.Context, actor Actor, f domain.KnowledgeFilter) ([]domain.Knowledge, error)
	GetKnowledge(ctx context.Context, actor Actor, id domain.KnowledgeID) (domain.Knowledge, error)
	GetKnowledgeBySlug(ctx context.Context, actor Actor, slug string) (domain.Knowledge, error)
	WriteKnowledge(ctx context.Context, actor Actor, in WriteKnowledgeInput) (domain.Knowledge, error)
	UpdateKnowledge(ctx context.Context, actor Actor, id domain.KnowledgeID, in UpdateKnowledgeInput) (domain.Knowledge, error)
	DeleteKnowledge(ctx context.Context, actor Actor, id domain.KnowledgeID) error
}

type WriteKnowledgeInput struct {
	// ProjectID is optional. When set it is checked against the actor's
	// membership, so naming a project is not a way to learn one exists.
	ProjectID domain.ProjectID
	// Slug is derived from the title when empty, and a clash is resolved with
	// a suffix; an explicitly requested one that is taken is a conflict.
	Slug  string
	Title string
	Body  string
	Tags  []string

	Symptom      string
	Errors       []string
	Cause        string
	Fix          string
	Verification string
	Source       string
}

// UpdateKnowledgeInput leaves a nil field alone, so a caller can change one
// field without reading the record first.
type UpdateKnowledgeInput struct {
	ProjectID *domain.ProjectID
	Slug      *string
	Title     *string
	Body      *string
	Tags      *[]string

	Symptom      *string
	Errors       *[]string
	Cause        *string
	Fix          *string
	Verification *string
	Source       *string
}

type InterviewUseCase interface {
	StartInterview(ctx context.Context, actor Actor, ticket domain.IssueID) (domain.Interview, bool, error)
	CurrentInterview(ctx context.Context, actor Actor, ticket domain.IssueID) (domain.Interview, error)
	ListInterviews(ctx context.Context, actor Actor, ticket domain.IssueID) ([]domain.Interview, error)
	PatchInterview(ctx context.Context, actor Actor, ticket domain.IssueID, patch []byte) (InterviewPatchSummary, error)
	PendingSends(ctx context.Context, actor Actor, ticket domain.IssueID) ([]domain.InterviewEvent, error)
	// PagePath is where the interview page lives, relative to the web app's
	// origin. Empty when the ticket's project has no domain, which the page's
	// route needs.
	PagePath(ctx context.Context, actor Actor, ticket domain.IssueID) (string, error)
	SendToInterview(ctx context.Context, actor Actor, ticket domain.IssueID, actions []domain.SendAction) (domain.InterviewEvent, error)
	FinishInterview(ctx context.Context, actor Actor, ticket domain.IssueID, answer, doc string) (domain.Interview, error)
}

type DecisionUseCase interface {
	ListDecisions(ctx context.Context, actor Actor, project domain.ProjectID, f domain.DecisionFilter) ([]domain.Decision, error)
	GetDecision(ctx context.Context, actor Actor, project domain.ProjectID, number int) (domain.Decision, error)
	DecisionHistory(ctx context.Context, actor Actor, project domain.ProjectID, number int) ([]domain.DecisionVersion, error)
	ReviseDecision(ctx context.Context, actor Actor, project domain.ProjectID, number int, content domain.DecisionContent) (domain.Decision, error)
	DecideDecision(ctx context.Context, actor Actor, project domain.ProjectID, number int, to domain.DecisionStatus) (domain.Decision, error)
	SupersedeDecision(ctx context.Context, actor Actor, project domain.ProjectID, number int) (domain.Decision, error)
}

type InterviewPatchSummary struct {
	Interview domain.Interview
	Round     int
	Added     int
	Answered  int
	Handled   int
}

type FeedbackUseCase interface {
	LoadFeedback(ctx context.Context, actor Actor, host, page string) (domain.FeedbackPage, error)
	ListFeedbackMembers(ctx context.Context, actor Actor, host string) ([]domain.Member, error)
	CreateFeedbackThread(ctx context.Context, actor Actor, t domain.FeedbackThread) (domain.FeedbackThread, error)
	SetFeedbackThreadResolved(ctx context.Context, actor Actor, widgetID string, resolved bool) (domain.FeedbackThread, error)
	MoveFeedbackThread(ctx context.Context, actor Actor, widgetID string, anchor domain.FeedbackAnchor) (domain.FeedbackThread, error)
	DeleteFeedbackThread(ctx context.Context, actor Actor, widgetID string) error
	AddFeedbackMessage(ctx context.Context, actor Actor, threadWidgetID string, m domain.FeedbackMessage) (domain.FeedbackMessage, error)
	DeleteFeedbackMessage(ctx context.Context, actor Actor, threadWidgetID, messageWidgetID string) error

	CreateFeedbackDoc(ctx context.Context, actor Actor, d domain.FeedbackDoc) (domain.FeedbackDoc, error)
	MoveFeedbackDoc(ctx context.Context, actor Actor, widgetID string, anchor domain.FeedbackAnchor) (domain.FeedbackDoc, error)
	DeleteFeedbackDoc(ctx context.Context, actor Actor, widgetID string) error
	AddFeedbackCorrection(ctx context.Context, actor Actor, docWidgetID string, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error)
	SetFeedbackCorrectionStatus(ctx context.Context, actor Actor, docWidgetID, correctionWidgetID string, status domain.CorrectionStatus) (domain.FeedbackCorrection, error)
	DeleteFeedbackCorrection(ctx context.Context, actor Actor, docWidgetID, correctionWidgetID string) error

	ListProjectSites(ctx context.Context, actor Actor, project domain.ProjectID) ([]domain.ProjectSite, error)
	AddProjectSite(ctx context.Context, actor Actor, project domain.ProjectID, host string) (domain.ProjectSite, error)
	RemoveProjectSite(ctx context.Context, actor Actor, project domain.ProjectID, host string) error

	ListProjectFeedback(ctx context.Context, actor Actor, project domain.ProjectID, includeDismissed bool) (domain.FeedbackPage, error)
	DismissFeedbackThread(ctx context.Context, actor Actor, widgetID string) (domain.FeedbackThread, error)
	DismissFeedbackDoc(ctx context.Context, actor Actor, widgetID string) (domain.FeedbackDoc, error)
	CreateTicketFromThread(ctx context.Context, actor Actor, widgetID string) (domain.Issue, error)
	CreateTicketFromDoc(ctx context.Context, actor Actor, widgetID string) (domain.Issue, error)
}
