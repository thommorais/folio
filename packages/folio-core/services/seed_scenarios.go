package services

import (
	"context"
	"errors"
	"fmt"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

const ScenariosSlug = "scenarios"

var overdue = "2026-09-01T00:00:00Z"

// scenarioSeed writes the "scenarios" project: one record for every situation
// the interface has to explain, so a screen can be checked against each state
// instead of against whatever the demo happened to contain. Each record's body
// opens with "Situation:", the thing to look at. The first failure is kept and
// later calls become no-ops, so the grouping below stays readable.
type scenarioSeed struct {
	ctx     context.Context
	uc      SeedUseCases
	actor   ports.Actor
	project domain.ProjectID
	report  *SeedReport
	err     error
}

func seedScenarios(ctx context.Context, uc SeedUseCases, actor ports.Actor, report *SeedReport) error {
	project, err := uc.Projects.CreateProject(ctx, actor, ports.CreateProjectInput{
		Slug:  ScenariosSlug,
		Name:  "Scenarios",
		Descr: "One record for every situation the interface has to explain. Read each Situation line.",
	})
	if err != nil {
		if errors.Is(err, domain.ErrConflict) {
			return nil
		}
		return fmt.Errorf("scenarios project: %w", err)
	}
	report.Projects++

	s := &scenarioSeed{ctx: ctx, uc: uc, actor: actor, project: project.ID, report: report}

	s.plainTickets()
	s.cycles()
	s.hierarchy()
	s.wayfinder()
	s.plans()
	s.todos()
	s.entries()

	return s.err
}

func (s *scenarioSeed) fail(what string, err error) {
	if s.err == nil {
		s.err = fmt.Errorf("scenario %q: %w", what, err)
	}
}

func (s *scenarioSeed) ticket(in ports.CreateIssueInput) domain.Issue {
	in.Kind = domain.IssueTicket
	return s.issue(in)
}

func (s *scenarioSeed) todo(in ports.CreateIssueInput) domain.Issue {
	in.Kind = domain.IssueTodo
	return s.issue(in)
}

func (s *scenarioSeed) issue(in ports.CreateIssueInput) domain.Issue {
	if s.err != nil {
		return domain.Issue{}
	}
	in.ProjectID = s.project
	created, err := s.uc.Issues.CreateIssue(s.ctx, s.actor, in)
	if err != nil {
		s.fail(in.Title, err)
		return domain.Issue{}
	}
	if in.Kind == domain.IssueTicket {
		s.report.Tickets++
	} else {
		s.report.Todos++
	}
	return created
}

func (s *scenarioSeed) update(issue domain.Issue, in ports.UpdateIssueInput) {
	if s.err != nil {
		return
	}
	if _, err := s.uc.Issues.UpdateIssue(s.ctx, s.actor, issue.ID, in); err != nil {
		s.fail(issue.Title, err)
	}
}

func (s *scenarioSeed) archive(issue domain.Issue) {
	archived := true
	s.update(issue, ports.UpdateIssueInput{Archived: &archived})
}

func (s *scenarioSeed) setStatus(issue domain.Issue, status domain.IssueStatus) {
	s.update(issue, ports.UpdateIssueInput{Status: &status})
}

// answer closes a decision the way `folio ticket resolve --detail` does: the
// reasoning becomes a resolution entry and the ticket carries the one-liner.
func (s *scenarioSeed) answer(decision domain.Issue, answer, detail string) {
	if s.err != nil {
		return
	}
	entry, err := s.uc.Entries.WriteEntry(s.ctx, s.actor, ports.WriteEntryInput{
		ProjectID: s.project, Kind: domain.EntryResolution, IssueID: decision.ID,
		Title: "Resolution: " + decision.Title, Body: detail,
	})
	if err != nil {
		s.fail(decision.Title, err)
		return
	}
	done := domain.IssueDone
	s.update(decision, ports.UpdateIssueInput{Status: &done, Resolution: &answer, ResolutionEntry: &entry.ID})
}

func (s *scenarioSeed) ruleOut(decision domain.Issue, why string) {
	cancelled := domain.IssueCancelled
	s.update(decision, ports.UpdateIssueInput{Status: &cancelled, Resolution: &why})
}

func (s *scenarioSeed) log(in ports.WriteEntryInput) {
	if s.err != nil {
		return
	}
	in.ProjectID, in.Kind = s.project, domain.EntryLog
	if in.Title == "" {
		in.Title = "Work log"
	}
	if _, err := s.uc.Entries.WriteEntry(s.ctx, s.actor, in); err != nil {
		s.fail(in.Title, err)
		return
	}
	s.report.WorkLogs++
}

func (s *scenarioSeed) plan(in ports.CreatePlanInput) domain.Plan {
	if s.err != nil {
		return domain.Plan{}
	}
	in.ProjectID = s.project
	for i := range in.Todos {
		in.Todos[i].ProjectID = s.project
		in.Todos[i].Kind = domain.IssueTodo
	}
	created, err := s.uc.Plans.CreatePlan(s.ctx, s.actor, in)
	if err != nil {
		s.fail(in.Title, err)
		return domain.Plan{}
	}
	s.report.Plans++
	s.report.Todos += len(in.Todos)
	return created
}

// cycle replays a round through the API: phases move one step at a time and a
// round is resolved before the next opens. Logs are written while it is open,
// which is what stamps them with it.
func (s *scenarioSeed) cycle(ticket domain.Issue, phase domain.Phase, mapID domain.IssueID, resolution string, logs ...string) {
	if s.err != nil {
		return
	}
	cycle, err := s.uc.Cycles.OpenCycle(s.ctx, s.actor, ticket.ID)
	if err != nil {
		s.fail(ticket.Title+": open cycle", err)
		return
	}
	s.report.Cycles++

	if mapID != "" {
		if cycle, err = s.uc.Cycles.SetCycleMap(s.ctx, s.actor, cycle.ID, mapID); err != nil {
			s.fail(ticket.Title+": plan with map", err)
			return
		}
	}
	for _, next := range phaseOrder[1:] {
		if cycle.Phase == phase {
			break
		}
		if cycle, err = s.uc.Cycles.AdvancePhase(s.ctx, s.actor, cycle.ID, next); err != nil {
			s.fail(ticket.Title+": advance to "+string(next), err)
			return
		}
	}
	for _, body := range logs {
		s.log(ports.WriteEntryInput{IssueID: ticket.ID, CycleID: cycle.ID, Body: body})
	}
	if resolution != "" {
		if _, err := s.uc.Cycles.ResolveCycle(s.ctx, s.actor, cycle.ID, resolution); err != nil {
			s.fail(ticket.Title+": resolve cycle", err)
		}
	}
}

func (s *scenarioSeed) plainTickets() {
	s.ticket(ports.CreateIssueInput{
		Slug: "open-ticket-with-nothing-under-it", Title: "Open ticket with nothing under it",
		Body: "Situation: the emptiest ticket. No cycle, no children, no plans, no todos, no logs.",
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-every-field-set", Title: "Ticket with every field set",
		Status: domain.IssueInProgress, Priority: domain.PriorityHigh, Size: domain.SizeL,
		Assignee: s.actor.UserID, DueDate: new(overdue), ExternalRef: "SCN-1", Tags: []string{"design", "web"},
		Body: "Situation: priority, size, assignee, an overdue due date, an external reference and tags all at once.",
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-the-blocked-status", Title: "Ticket with the blocked status and no blocker",
		Status: domain.IssueBlocked,
		Body:   "Situation: status blocked set by hand. Nothing it depends on is open, so the derived flag is off.",
	})
	blocker := s.ticket(ports.CreateIssueInput{
		Slug: "open-ticket-that-blocks-another", Title: "Open ticket that blocks another",
		Body: "Situation: the blocker. Finish this and the ticket below unblocks.",
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "ticket-blocked-by-an-open-ticket", Title: "Ticket blocked by an open ticket",
		DependsOn: []domain.IssueID{blocker.ID},
		Body:      "Situation: derived blocked. The blocker is named only in Depends on.",
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "done-ticket", Title: "Done ticket", Status: domain.IssueDone,
		Body: "Situation: finished work with no cycle.",
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "cancelled-ticket", Title: "Cancelled ticket", Status: domain.IssueCancelled,
		Body: "Situation: cancelled, so the status is locked. A cancelled issue cannot be reopened.",
	})

	archived := s.ticket(ports.CreateIssueInput{
		Slug: "archived-ticket", Title: "Archived ticket with todos under it",
		Body: "Situation: archived. Open the Archived filter to find it. Its todos hang under it and must not appear on the todos page.",
	})
	s.todo(ports.CreateIssueInput{Title: "Todo under an archived ticket", ParentID: archived.ID})
	s.todo(ports.CreateIssueInput{Title: "Another todo under an archived ticket", ParentID: archived.ID, Status: domain.IssueDone})
	s.archive(archived)
}

func (s *scenarioSeed) cycles() {
	open := s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-an-open-cycle", Title: "Ticket with an open cycle",
		Status: domain.IssueInProgress,
		Body:   "Situation: cycle 1 is open at do. Marking the ticket done is refused until the cycle is resolved.",
	})
	s.cycle(open, domain.PhaseDo, "", "", "Started the work. Nothing resolved yet.")

	rounds := s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-two-rounds", Title: "Ticket with two rounds",
		Status: domain.IssueInProgress,
		Body:   "Situation: cycle 1 resolved, cycle 2 open at check. One log sits outside any cycle and shows in the Work log; the others show in their cycle.",
	})
	s.log(ports.WriteEntryInput{IssueID: rounds.ID, Body: "Written before any cycle opened, so it belongs to no round."})
	s.cycle(rounds, domain.PhaseAct, "", "Shipped the first pass. It works but hides the structure.",
		"First pass landed behind a flag.", "Checked it against real data.")
	s.cycle(rounds, domain.PhaseCheck, "", "", "Second round: rebuilding the structure view.")

	closed := s.ticket(ports.CreateIssueInput{
		Slug: "done-ticket-with-a-resolved-cycle", Title: "Done ticket with a resolved cycle",
		Status: domain.IssueInProgress,
		Body:   "Situation: closing needs a resolution on the current cycle. This one has it.",
	})
	s.cycle(closed, domain.PhaseAct, "", "Shipped and verified.", "Verified on production data.")
	s.setStatus(closed, domain.IssueDone)

	resume := s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-a-handoff", Title: "Ticket with a handoff note",
		Status: domain.IssueInProgress,
		Body:   "Situation: a session ended mid-task and left a handoff for the next one.",
	})
	s.cycle(resume, domain.PhaseDo, "", "", "Wired the endpoint. The pagination test still fails.")
	if s.err == nil {
		if _, err := s.uc.Entries.WriteEntry(s.ctx, s.actor, ports.WriteEntryInput{
			ProjectID: s.project, Kind: domain.EntryHandoff, IssueID: resume.ID,
			Title: "Handoff", Body: "Next: fix the pagination test, then open the PR.",
		}); err != nil {
			s.fail("handoff", err)
		}
	}
}

func (s *scenarioSeed) hierarchy() {
	parent := s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-sub-tickets", Title: "Ticket with sub-tickets",
		Status: domain.IssueInProgress,
		Body:   "Situation: plain tickets nested under a ticket, three levels deep. The parent lists them; each links back up.",
	})
	first := s.ticket(ports.CreateIssueInput{Slug: "sub-ticket-open", Title: "Sub-ticket, open", ParentID: parent.ID})
	s.ticket(ports.CreateIssueInput{Slug: "sub-ticket-done", Title: "Sub-ticket, done", ParentID: parent.ID, Status: domain.IssueDone})
	s.ticket(ports.CreateIssueInput{Slug: "grandchild-ticket", Title: "Grandchild ticket", ParentID: first.ID})
	s.todo(ports.CreateIssueInput{Title: "Todo filed directly under the parent ticket", ParentID: parent.ID})
}

func (s *scenarioSeed) wayfinder() {
	work := s.ticket(ports.CreateIssueInput{
		Slug: "work-planned-by-two-maps", Title: "Work planned by two maps",
		Status: domain.IssueInProgress, Priority: domain.PriorityHigh,
		Body: "Situation: the full wayfinder shape. Cycle 1 was planned by a cleared map and resolved; cycle 2 is held in plan by a second map with open decisions.",
	})

	cleared := s.ticket(ports.CreateIssueInput{
		Slug: "first-map-cleared", Title: "First map, cleared", ParentID: work.ID,
		Wayfinder: domain.WayfinderMap, Status: domain.IssueInProgress,
		Body: "Situation: every decision closed, so the cycle could leave plan and the map went done.",
	})
	shape := s.ticket(ports.CreateIssueInput{Slug: "decide-the-shape", Title: "Decide the shape", ParentID: cleared.ID, Wayfinder: domain.WayfinderGrilling})
	size := s.ticket(ports.CreateIssueInput{Slug: "how-big-can-it-get", Title: "How big can it get", ParentID: cleared.ID, Wayfinder: domain.WayfinderResearch})
	lib := s.ticket(ports.CreateIssueInput{Slug: "embed-a-library", Title: "Embed a library", ParentID: cleared.ID, Wayfinder: domain.WayfinderTask})
	s.answer(shape, "A graph. The tree hides blockers.", "Tree, board and graph all fit the data. The graph is the only one that shows why something cannot start.")
	s.answer(size, "Readable to about 60 nodes.", "Past 60 children the hand-rolled layout stops being legible.")
	s.ruleOut(lib, "Out of scope: the spike put the ceiling well above any map we build.")
	rail := s.ticket(ports.CreateIssueInput{
		Slug: "prototype-the-rail", Title: "Prototype the rail", ParentID: cleared.ID,
		Wayfinder: domain.WayfinderPrototype, DependsOn: []domain.IssueID{shape.ID},
	})
	s.answer(rail, "Vertical rail works.", "Four phases read cleanly top to bottom.")
	s.cycle(work, domain.PhaseAct, cleared.ID, "Shipped the flat list. Useful, but it hides the graph.",
		"Planning with the first map.", "Closed the round.")

	held := s.ticket(ports.CreateIssueInput{
		Slug: "second-map-with-open-decisions", Title: "Second map, decisions open", ParentID: work.ID,
		Wayfinder: domain.WayfinderMap, Status: domain.IssueInProgress,
		Body: "Situation: plan holds. The cycle cannot leave plan or resolve, and the map cannot be set done, until the open decisions close.",
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "open-research-takeable", Title: "Open research, ready to take", ParentID: held.ID,
		Wayfinder: domain.WayfinderResearch,
		Body:      "Situation: a decision with no blocker and no answer. Done is disabled until an answer is recorded.",
	})
	grill := s.ticket(ports.CreateIssueInput{
		Slug: "grilling-in-progress", Title: "Grilling in progress", ParentID: held.ID,
		Wayfinder: domain.WayfinderGrilling, Status: domain.IssueInProgress, Assignee: s.actor.UserID,
	})
	s.ticket(ports.CreateIssueInput{
		Slug: "prototype-blocked-by-the-grilling", Title: "Prototype blocked by the grilling", ParentID: held.ID,
		Wayfinder: domain.WayfinderPrototype, DependsOn: []domain.IssueID{grill.ID},
		Body: "Situation: a decision blocked by another decision. It is not takeable until the grilling answers.",
	})
	answered := s.ticket(ports.CreateIssueInput{Slug: "answered-research", Title: "Answered research", ParentID: held.ID, Wayfinder: domain.WayfinderResearch})
	s.answer(answered, "Four hundred is the ceiling.", "Measured on the largest project.")
	ruled := s.ticket(ports.CreateIssueInput{Slug: "ruled-out-task", Title: "Ruled-out task", ParentID: held.ID, Wayfinder: domain.WayfinderTask})
	s.ruleOut(ruled, "Out of scope for this round.")
	gone := s.ticket(ports.CreateIssueInput{
		Slug: "archived-decision", Title: "Archived decision", ParentID: held.ID, Wayfinder: domain.WayfinderResearch,
		Body: "Situation: archived while open. It must not hold the plan.",
	})
	s.archive(gone)
	s.cycle(work, domain.PhasePlan, held.ID, "")
	s.todo(ports.CreateIssueInput{Title: "Build step under the work ticket", ParentID: work.ID, Status: domain.IssueInProgress})
	s.todo(ports.CreateIssueInput{Title: "Build step waiting on the plan", ParentID: work.ID})

	legacy := s.ticket(ports.CreateIssueInput{
		Slug: "work-with-a-map-marked-done-early", Title: "Work with a map marked done early",
		Status: domain.IssueInProgress,
		Body:   "Situation: a state the server no longer lets you reach by editing. The map is done while its decisions are open.",
	})
	early := s.ticket(ports.CreateIssueInput{
		Slug: "map-marked-done-early", Title: "Map marked done early", ParentID: legacy.ID,
		Wayfinder: domain.WayfinderMap, Status: domain.IssueDone,
	})
	s.ticket(ports.CreateIssueInput{Slug: "decision-under-a-done-map", Title: "Decision under a done map", ParentID: early.ID, Wayfinder: domain.WayfinderResearch})
	s.ticket(ports.CreateIssueInput{
		Slug: "second-decision-under-a-done-map", Title: "Second decision under a done map", ParentID: early.ID,
		Wayfinder: domain.WayfinderGrilling, Status: domain.IssueInProgress,
	})
	s.cycle(legacy, domain.PhasePlan, early.ID, "")

	empty := s.ticket(ports.CreateIssueInput{
		Slug: "work-with-an-empty-map", Title: "Work with an empty map",
		Status: domain.IssueInProgress,
		Body:   "Situation: a map with no decisions yet. Nothing holds the plan, so the cycle can move on.",
	})
	nothing := s.ticket(ports.CreateIssueInput{Slug: "empty-map", Title: "Empty map", ParentID: empty.ID, Wayfinder: domain.WayfinderMap, Status: domain.IssueInProgress})
	s.cycle(empty, domain.PhasePlan, nothing.ID, "")

	clear := s.ticket(ports.CreateIssueInput{
		Slug: "work-with-every-decision-closed", Title: "Work with every decision closed",
		Status: domain.IssueInProgress,
		Body:   "Situation: all decisions are answered but the cycle is still in plan and the map still in progress. Both can move on.",
	})
	ready := s.ticket(ports.CreateIssueInput{Slug: "map-ready-to-close", Title: "Map ready to close", ParentID: clear.ID, Wayfinder: domain.WayfinderMap, Status: domain.IssueInProgress})
	last := s.ticket(ports.CreateIssueInput{Slug: "last-decision", Title: "Last decision", ParentID: ready.ID, Wayfinder: domain.WayfinderResearch})
	s.answer(last, "Settled.", "Nothing left to find out.")
	s.cycle(clear, domain.PhasePlan, ready.ID, "")

	orphan := s.ticket(ports.CreateIssueInput{
		Slug: "orphan-decision-with-an-answer", Title: "Orphan decision with an answer", Wayfinder: domain.WayfinderGrilling,
		Body: "Situation: a decision with no map above it, so its parent link goes to the tickets list.",
	})
	s.answer(orphan, "Use the graph.", "Decided before the map existed.")
	s.ticket(ports.CreateIssueInput{
		Slug: "orphan-decision-unanswered", Title: "Orphan decision, unanswered", Wayfinder: domain.WayfinderResearch,
		Body: "Situation: an open decision with no parent. It cannot be marked done without an answer.",
	})
}

func (s *scenarioSeed) plans() {
	host := s.ticket(ports.CreateIssueInput{
		Slug: "ticket-with-a-plan", Title: "Ticket with a plan",
		Status: domain.IssueInProgress,
		Body:   "Situation: a plan filed under a ticket, with todos in every status.",
	})
	mixed := s.plan(ports.CreatePlanInput{
		IssueID: host.ID, Title: "Plan with todos in every status", Status: domain.PlanActive,
		Goal: "Situation: progress counts done against everything not cancelled.",
		Todos: []ports.CreateIssueInput{
			{Title: "Plan todo, done", Status: domain.IssueDone},
			{Title: "Plan todo, in progress", Status: domain.IssueInProgress},
			{Title: "Plan todo, open"},
			{Title: "Plan todo, blocked by hand", Status: domain.IssueBlocked},
			{Title: "Plan todo, cancelled", Status: domain.IssueCancelled},
		},
	})
	if s.err == nil {
		todos, err := s.uc.Issues.ListIssues(s.ctx, s.actor, s.project, domain.IssueFilter{PlanID: mixed.ID})
		if err != nil {
			s.fail("plan todos", err)
		} else if len(todos) > 0 {
			s.todo(ports.CreateIssueInput{
				Title: "Todo in a plan with a parent todo as well", PlanID: mixed.ID, ParentID: todos[0].ID,
			})
		}
	}
	s.log(ports.WriteEntryInput{PlanID: mixed.ID, Body: "A log written against the plan itself."})

	s.plan(ports.CreatePlanInput{
		Title: "Loose draft plan with no todos", Status: domain.PlanDraft,
		Goal: "Situation: a plan under no ticket and holding nothing yet.",
	})
	s.plan(ports.CreatePlanInput{
		Title: "Finished plan", Status: domain.PlanDone, Goal: "Situation: done, with every todo done.",
		Todos: []ports.CreateIssueInput{{Title: "Finished plan step one", Status: domain.IssueDone}, {Title: "Finished plan step two", Status: domain.IssueDone}},
	})
	s.plan(ports.CreatePlanInput{
		Title: "Abandoned plan", Status: domain.PlanAbandoned, Goal: "Situation: abandoned with todos left open.",
		Todos: []ports.CreateIssueInput{{Title: "Abandoned plan step"}},
	})

	held, err := s.uc.Issues.GetIssueBySlug(s.ctx, s.actor, s.project, "second-map-with-open-decisions")
	if s.err == nil && err != nil {
		s.fail("lookup of the second map", err)
		return
	}
	s.plan(ports.CreatePlanInput{
		IssueID: held.ID, Title: "Plan filed under a map", Status: domain.PlanDraft,
		Goal: "Situation: a plan whose parent is a map, not the work ticket.",
	})
}

func (s *scenarioSeed) todos() {
	loose := s.todo(ports.CreateIssueInput{Title: "Loose todo", Body: "Situation: no ticket and no plan, so it is on the todos page."})
	nested := s.todo(ports.CreateIssueInput{Title: "Loose todo with nested todos"})
	child := s.todo(ports.CreateIssueInput{Title: "Nested todo, open", ParentID: nested.ID})
	s.todo(ports.CreateIssueInput{Title: "Nested todo, done", ParentID: nested.ID, Status: domain.IssueDone})
	s.todo(ports.CreateIssueInput{Title: "Todo nested two levels deep", ParentID: child.ID})
	s.todo(ports.CreateIssueInput{
		Title: "Todo blocked by another todo", DependsOn: []domain.IssueID{loose.ID},
		Body: "Situation: derived blocked. The blocker is the first loose todo.",
	})
	s.todo(ports.CreateIssueInput{Title: "Todo with the blocked status", Status: domain.IssueBlocked})
	s.todo(ports.CreateIssueInput{Title: "Todo, in progress and assigned", Status: domain.IssueInProgress, Assignee: s.actor.UserID})
	s.todo(ports.CreateIssueInput{Title: "Todo, done", Status: domain.IssueDone})
	s.todo(ports.CreateIssueInput{Title: "Todo, cancelled", Status: domain.IssueCancelled, Body: "Situation: cancelled, so its status is locked."})
	s.todo(ports.CreateIssueInput{Title: "Todo, overdue and sized", DueDate: new(overdue), Size: domain.SizeM, Priority: domain.PriorityHigh})
	gone := s.todo(ports.CreateIssueInput{Title: "Archived loose todo", Body: "Situation: archived, so it only shows under the Archived filter."})
	s.archive(gone)
	s.log(ports.WriteEntryInput{IssueID: nested.ID, Body: "A work log written against a todo."})
}

func (s *scenarioSeed) entries() {
	if s.err != nil {
		return
	}
	write := func(in ports.WriteEntryInput) {
		in.ProjectID = s.project
		if _, err := s.uc.Entries.WriteEntry(s.ctx, s.actor, in); err != nil {
			s.fail(in.Title, err)
			return
		}
		if in.Kind == domain.EntryJournal {
			s.report.Journal++
		} else {
			s.report.Docs++
		}
	}
	write(ports.WriteEntryInput{
		Kind: domain.EntryJournal, Title: "Journal entry with a branch and a pull request",
		Branch: "feat/scenarios", PR: "42", Tags: []string{"release"},
		Body: "Situation: a project-level journal entry that is not filed under any ticket.",
	})
	write(ports.WriteEntryInput{
		Kind: domain.EntryDoc, Slug: "how-the-scenarios-are-organised", Title: "How the scenarios are organised",
		Body: "Every record here opens with a Situation line. Tickets are grouped by what they exercise: plain states, cycles, hierarchy, wayfinder maps, plans and todos.",
	})
}
