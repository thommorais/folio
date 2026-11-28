// Package ports declares the contracts between the folio domain and the world
// around it. Driven ports (repositories, clock, logger) are implemented by
// adapters; driving ports (use cases) are implemented by services and called
// by adapters such as the REST API, an MCP server or a CLI.
package ports

import (
	"context"
	"time"

	"folio/folio-core/domain"
)

// ProjectRepository stores projects and their membership. Implementations are
// responsible for tenancy: every method takes the acting user, and must not
// return projects that user cannot see.
type ProjectRepository interface {
	List(ctx context.Context, actor domain.UserID, includeArchived bool) ([]domain.Project, error)
	GetByID(ctx context.Context, id domain.ProjectID) (domain.Project, error)
	GetBySlug(ctx context.Context, in domain.DomainID, slug string) (domain.Project, error)
	// NamesIn lists the names of every project in a domain, archived ones
	// included, leaving out the project being renamed.
	NamesIn(ctx context.Context, in domain.DomainID, except domain.ProjectID) ([]string, error)
	Create(ctx context.Context, p domain.Project) (domain.Project, error)
	Update(ctx context.Context, p domain.Project) (domain.Project, error)
	Delete(ctx context.Context, id domain.ProjectID) error

	AddMember(ctx context.Context, id domain.ProjectID, user domain.UserID, role domain.Role) error
	RemoveMember(ctx context.Context, id domain.ProjectID, user domain.UserID) error
	SetMemberRole(ctx context.Context, id domain.ProjectID, user domain.UserID, role domain.Role) error
	// FindUserByEmail resolves an invite target. Returns domain.ErrNotFound
	// when no account exists for the address.
	FindUserByEmail(ctx context.Context, email string) (domain.UserID, error)
}

type DomainRepository interface {
	List(ctx context.Context, user domain.UserID) ([]domain.Domain, error)
	GetByID(ctx context.Context, id domain.DomainID) (domain.Domain, error)
	GetBySlug(ctx context.Context, client domain.ClientID, slug string) (domain.Domain, error)
	Create(ctx context.Context, d domain.Domain) (domain.Domain, error)
	Update(ctx context.Context, d domain.Domain) (domain.Domain, error)
}

type ClientRepository interface {
	List(ctx context.Context, user domain.UserID) ([]domain.Client, error)
	GetByID(ctx context.Context, id domain.ClientID) (domain.Client, error)
	GetBySlug(ctx context.Context, slug string) (domain.Client, error)
	Update(ctx context.Context, c domain.Client) (domain.Client, error)
}

type PlanRepository interface {
	List(ctx context.Context, project domain.ProjectID, statuses []domain.PlanStatus) ([]domain.Plan, error)
	// ListByTicket returns every plan under a ticket, so deleting the ticket
	// can detach them.
	ListByIssue(ctx context.Context, issue domain.IssueID) ([]domain.Plan, error)
	GetByID(ctx context.Context, id domain.PlanID) (domain.Plan, error)
	Create(ctx context.Context, p domain.Plan) (domain.Plan, error)
	Update(ctx context.Context, p domain.Plan) (domain.Plan, error)
	Delete(ctx context.Context, id domain.PlanID) error
}

type IssueRepository interface {
	List(ctx context.Context, project domain.ProjectID, f domain.IssueFilter) ([]domain.Issue, error)
	ListByParent(ctx context.Context, parent domain.IssueID) ([]domain.Issue, error)
	ListByPlan(ctx context.Context, plan domain.PlanID) ([]domain.Issue, error)
	GetByID(ctx context.Context, id domain.IssueID) (domain.Issue, error)
	GetBySlug(ctx context.Context, project domain.ProjectID, slug string) (domain.Issue, error)
	Create(ctx context.Context, i domain.Issue) (domain.Issue, error)
	Update(ctx context.Context, i domain.Issue) (domain.Issue, error)
	Delete(ctx context.Context, id domain.IssueID) error

	Links(ctx context.Context, id domain.IssueID) ([]domain.IssueLink, error)
	LinksOfProject(ctx context.Context, project domain.ProjectID) ([]domain.IssueLink, error)
	Link(ctx context.Context, from, to domain.IssueID, kind domain.LinkKind) error
	Unlink(ctx context.Context, from, to domain.IssueID, kind domain.LinkKind) error
	SetLinks(ctx context.Context, from domain.IssueID, kind domain.LinkKind, to []domain.IssueID) error
}

type EntryRepository interface {
	List(ctx context.Context, project domain.ProjectID, f domain.EntryFilter) ([]domain.Entry, error)
	GetByID(ctx context.Context, id domain.EntryID) (domain.Entry, error)
	GetBySlug(ctx context.Context, project domain.ProjectID, slug string) (domain.Entry, error)
	Create(ctx context.Context, e domain.Entry) (domain.Entry, error)
	Update(ctx context.Context, e domain.Entry) (domain.Entry, error)
	Delete(ctx context.Context, id domain.EntryID) error
}

type TagTarget string

const (
	TagIssue TagTarget = "issue"
	TagEntry TagTarget = "entry"
)

type TagRepository interface {
	ListByDomain(ctx context.Context, domainID domain.DomainID) ([]domain.Tag, error)
	Ensure(ctx context.Context, domainID domain.DomainID, names []string) ([]domain.Tag, error)
	TagsOf(ctx context.Context, target TagTarget, ids []string) (map[string][]string, error)
	SetTags(ctx context.Context, target TagTarget, id string, domainID domain.DomainID, names []string) error
	IDsWithTags(ctx context.Context, target TagTarget, domainID domain.DomainID, names []string) ([]string, error)
}

type InterviewRepository interface {
	Create(ctx context.Context, i domain.Interview) (domain.Interview, error)
	GetByID(ctx context.Context, id domain.InterviewID) (domain.Interview, error)
	ListByIssue(ctx context.Context, issue domain.IssueID) ([]domain.Interview, error)
	Update(ctx context.Context, i domain.Interview) (domain.Interview, error)
	AppendEvent(ctx context.Context, i domain.Interview, actions []domain.SendAction, at time.Time) (domain.InterviewEvent, error)
	EventsAfter(ctx context.Context, id domain.InterviewID, seq int) ([]domain.InterviewEvent, error)
	Finish(ctx context.Context, i domain.Interview, ticket domain.Issue, resolution domain.Entry, decisions []domain.Decision) error
}

type DecisionRepository interface {
	Create(ctx context.Context, d domain.Decision) (domain.Decision, error)
	GetByID(ctx context.Context, id domain.DecisionID) (domain.Decision, error)
	GetByNumber(ctx context.Context, project domain.ProjectID, number int) (domain.Decision, error)
	List(ctx context.Context, project domain.ProjectID, f domain.DecisionFilter) ([]domain.Decision, error)
	Update(ctx context.Context, d domain.Decision, v domain.DecisionVersion) (domain.Decision, error)
	Supersede(ctx context.Context, replacement domain.Decision, rv domain.DecisionVersion, old domain.Decision, ov domain.DecisionVersion) error
	Versions(ctx context.Context, id domain.DecisionID) ([]domain.DecisionVersion, error)
}

type SearchRepository interface {
	Search(ctx context.Context, project domain.ProjectID, q domain.SearchQuery) ([]domain.SearchHit, error)
	// SearchAcross ranks one result set over several projects at once.
	// Running Search per project and merging would compare bm25 scores from
	// separate queries, which are not on a common scale.
	SearchAcross(ctx context.Context, projects []domain.ProjectID, q domain.SearchQuery) ([]domain.SearchHit, error)
}

type ShareRepository interface {
	List(ctx context.Context, project domain.ProjectID) ([]domain.Share, error)
	GetByID(ctx context.Context, id domain.ShareID) (domain.Share, error)
	GetByToken(ctx context.Context, token string) (domain.Share, error)
	Create(ctx context.Context, s domain.Share) (domain.Share, error)
	Delete(ctx context.Context, id domain.ShareID) error
	Touch(ctx context.Context, id domain.ShareID, at time.Time) error
}

// KnowledgeRepository stores notes that are not scoped to a project, so a
// lookup by slug needs no project to disambiguate: the namespace is global.
type KnowledgeRepository interface {
	List(ctx context.Context, f domain.KnowledgeFilter) ([]domain.Knowledge, error)
	GetByID(ctx context.Context, id domain.KnowledgeID) (domain.Knowledge, error)
	GetBySlug(ctx context.Context, slug string) (domain.Knowledge, error)
	Create(ctx context.Context, k domain.Knowledge) (domain.Knowledge, error)
	Update(ctx context.Context, k domain.Knowledge) (domain.Knowledge, error)
	Delete(ctx context.Context, id domain.KnowledgeID) error
}

type ProjectSiteRepository interface {
	ByHost(ctx context.Context, host string) (domain.ProjectSite, error)
	ListByProject(ctx context.Context, project domain.ProjectID) ([]domain.ProjectSite, error)
	Create(ctx context.Context, s domain.ProjectSite) (domain.ProjectSite, error)
	Delete(ctx context.Context, id domain.ProjectSiteID) error
}

type FeedbackRepository interface {
	ListThreads(ctx context.Context, project domain.ProjectID, host, page string) ([]domain.FeedbackThread, error)
	ThreadByWidgetID(ctx context.Context, widgetID string) (domain.FeedbackThread, error)
	CreateThread(ctx context.Context, t domain.FeedbackThread) (domain.FeedbackThread, error)
	UpdateThread(ctx context.Context, t domain.FeedbackThread) (domain.FeedbackThread, error)
	DeleteThread(ctx context.Context, id domain.FeedbackThreadID) error
	AddMessage(ctx context.Context, m domain.FeedbackMessage) (domain.FeedbackMessage, error)
	DeleteMessage(ctx context.Context, id domain.FeedbackMessageID) error

	ListDocs(ctx context.Context, project domain.ProjectID, host, page string) ([]domain.FeedbackDoc, error)
	DocByWidgetID(ctx context.Context, widgetID string) (domain.FeedbackDoc, error)
	CreateDoc(ctx context.Context, d domain.FeedbackDoc) (domain.FeedbackDoc, error)
	UpdateDoc(ctx context.Context, d domain.FeedbackDoc) (domain.FeedbackDoc, error)
	DeleteDoc(ctx context.Context, id domain.FeedbackDocID) error
	AddCorrection(ctx context.Context, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error)
	UpdateCorrection(ctx context.Context, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error)
	DeleteCorrection(ctx context.Context, id domain.FeedbackCorrectionID) error

	ListProjectThreads(ctx context.Context, project domain.ProjectID, includeDismissed bool) ([]domain.FeedbackThread, error)
	ListProjectDocs(ctx context.Context, project domain.ProjectID, includeDismissed bool) ([]domain.FeedbackDoc, error)
}
