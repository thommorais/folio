// Package folio wires the hexagon together. A driving adapter needs only the
// App returned here: it holds every use case, already bound to the
// PocketBase-backed repositories.
package folio

import (
	"log/slog"

	pbcore "ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/adapters/httpapi"
	"folio/folio-core/adapters/pb"
	"folio/folio-core/adapters/system"
	"folio/folio-core/ports"
	"folio/folio-core/services"
)

// App is the assembled set of use cases. Driving adapters depend on these
// interfaces, never on the services or repositories behind them.
type App struct {
	Projects   ports.ProjectUseCase
	Clients    ports.ClientUseCase
	Domains    ports.DomainUseCase
	Plans      ports.PlanUseCase
	Issues     ports.IssueUseCase
	Entries    ports.EntryUseCase
	Knowledge  ports.KnowledgeUseCase
	Search     ports.SearchUseCase
	Shares     ports.ShareUseCase
	Interviews ports.InterviewUseCase
	Decisions  ports.DecisionUseCase
	Feedback   ports.FeedbackUseCase
}

// New builds the use cases against a PocketBase app running in-process.
func New(app pbcore.App, logger *slog.Logger) *App {
	clock := system.Clock{}
	ids := system.IDGenerator{}
	log := system.NewLogger(logger)

	projectRepo := pb.NewProjectRepository(app)
	domainRepo := pb.NewDomainRepository(app)
	clientRepo := pb.NewClientRepository(app)
	planRepo := pb.NewPlanRepository(app)
	issueRepo := pb.NewIssueRepository(app)
	entryRepo := pb.NewEntryRepository(app)
	knowledgeRepo := pb.NewKnowledgeRepository(app)
	searchRepo := pb.NewSearchRepository(app)
	shareRepo := pb.NewShareRepository(app)
	interviewRepo := pb.NewInterviewRepository(app)
	decisionRepo := pb.NewDecisionRepository(app)

	guard := services.NewProjectGuard(projectRepo)
	issues := services.NewIssueService(issueRepo, planRepo, entryRepo, guard, clock, ids, log)
	plans := services.NewPlanService(planRepo, issueRepo, issues, guard, clock, ids, log)

	projects := services.NewProjectService(projectRepo, domainRepo, clientRepo, guard, clock, ids, log)

	return &App{
		Projects:   projects,
		Clients:    services.NewClientService(clientRepo, clock),
		Domains:    services.NewDomainService(domainRepo, clientRepo, projects, ids, clock),
		Plans:      plans,
		Issues:     issues,
		Entries:    services.NewEntryService(entryRepo, issueRepo, planRepo, guard, clock, ids, log),
		Knowledge:  services.NewKnowledgeService(knowledgeRepo, guard, clock, ids, log),
		Search:     services.NewSearchService(searchRepo, guard, projectRepo),
		Shares:     services.NewShareService(shareRepo, issueRepo, planRepo, issues, plans, guard, clock, ids, system.TokenGenerator{}, log),
		Interviews: services.NewInterviewService(interviewRepo, decisionRepo, issueRepo, projectRepo, domainRepo, guard, clock, ids, log),
		Decisions:  services.NewDecisionService(decisionRepo, guard, clock, ids, log),
		Feedback:   services.NewFeedbackService(pb.NewFeedbackRepository(app), pb.NewProjectSiteRepository(app), issues, guard, clock, ids, log),
	}
}

func (a *App) Deps() httpapi.Deps {
	return httpapi.Deps{
		Projects:   a.Projects,
		Clients:    a.Clients,
		Domains:    a.Domains,
		Plans:      a.Plans,
		Issues:     a.Issues,
		Entries:    a.Entries,
		Knowledge:  a.Knowledge,
		Search:     a.Search,
		Shares:     a.Shares,
		Interviews: a.Interviews,
		Decisions:  a.Decisions,
		Feedback:   a.Feedback,
	}
}

// Migrate installs the folio collections. It is idempotent and safe to call
// on every boot.
func Migrate(app pbcore.App) error {
	return pb.Register(app)
}
