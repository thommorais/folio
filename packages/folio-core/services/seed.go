package services

import (
	"context"
	"errors"
	"fmt"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

// SeedUseCases is the slice of the hexagon a seed needs. Taking the use case
// ports rather than the repositories means seeded data passes the same
// validation and permission checks as anything a client writes, so a seed
// that succeeds proves the API works.
type SeedUseCases struct {
	Projects ports.ProjectUseCase
	Plans    ports.PlanUseCase
	Issues   ports.IssueUseCase
	Entries  ports.EntryUseCase
}

// SeedReport counts what a seed run wrote.
type SeedReport struct {
	Projects int
	Tickets  int
	Plans    int
	Journal  int
	Docs     int
	WorkLogs int

	ScenariosProject domain.ProjectID
}

func (r SeedReport) String() string {
	return fmt.Sprintf("%d projects, %d tickets, %d plans, %d journal, %d docs, %d work logs",
		r.Projects, r.Tickets, r.Plans, r.Journal, r.Docs, r.WorkLogs)
}

// Seed writes the demo dataset as the given actor, who becomes the owner of
// every project it creates. It is not idempotent: a project whose slug is
// taken among the actor's projects is reused rather than recreated, so a second run adds this dataset's
// contents to it and duplicates whatever it wrote before.
func Seed(ctx context.Context, uc SeedUseCases, actor ports.Actor) (SeedReport, error) {
	var report SeedReport

	for _, spec := range seedProjects() {
		owned, err := uc.Projects.ListProjects(ctx, actor, true)
		if err != nil {
			return report, fmt.Errorf("project %q: %w", spec.project.Slug, err)
		}
		project, found := findProjectBySlug(owned, spec.project.Slug)
		if !found {
			if project, err = uc.Projects.CreateProject(ctx, actor, spec.project); err != nil {
				return report, fmt.Errorf("project %q: %w", spec.project.Slug, err)
			}
			report.Projects++
		}

		// Tickets come first: the plans below hang off the first one, so the
		// demo shows work organised under a ticket rather than only loose
		// under the project.
		issueIDs := make([]domain.IssueID, 0, len(spec.tickets))
		for _, ticket := range spec.tickets {
			ticket.ProjectID = project.ID
			created, err := uc.Issues.CreateIssue(ctx, actor, ticket)
			if err != nil {
				if errors.Is(err, domain.ErrConflict) {
					continue
				}
				return report, fmt.Errorf("ticket %q: %w", ticket.Title, err)
			}
			report.Tickets++
			issueIDs = append(issueIDs, created.ID)
		}

		// Plans are created with their tickets in one call, the same way an
		// agent drafting a plan would.
		planIDs := make([]domain.PlanID, 0, len(spec.plans))
		for i, plan := range spec.plans {
			plan.ProjectID = project.ID
			// Only the first plan is filed under the ticket, so the dataset
			// covers both a ticket with work under it and work that has none.
			if i == 0 && len(issueIDs) > 0 {
				plan.IssueID = issueIDs[0]
			}
			created, err := uc.Plans.CreatePlan(ctx, actor, plan)
			if err != nil {
				return report, fmt.Errorf("plan %q: %w", plan.Title, err)
			}
			report.Plans++
			report.Tickets += len(plan.Tickets)
			planIDs = append(planIDs, created.ID)
		}

		// Advance some steps so plans show real progress rather than 0%.
		for i, planID := range planIDs {
			if i >= len(spec.done) {
				break
			}
			steps, err := uc.Issues.ListIssues(ctx, actor, project.ID, domain.IssueFilter{PlanID: planID})
			if err != nil {
				return report, err
			}
			for j, status := range spec.done[i] {
				if j >= len(steps) {
					break
				}
				if _, err := uc.Issues.SetIssueStatus(ctx, actor, steps[j].ID, status); err != nil {
					return report, fmt.Errorf("step %q: %w", steps[j].Title, err)
				}
			}
		}

		for _, entry := range spec.journal {
			entry.ProjectID = project.ID
			entry.Kind = domain.EntryJournal
			if len(planIDs) > 0 && entry.PlanID == "" {
				entry.PlanID = planIDs[0]
			}
			if _, err := uc.Entries.WriteEntry(ctx, actor, entry); err != nil {
				return report, fmt.Errorf("log %q: %w", entry.Title, err)
			}
			report.Journal++
		}

		for _, doc := range spec.docs {
			doc.ProjectID = project.ID
			doc.Kind = domain.EntryDoc
			if _, err := uc.Entries.WriteEntry(ctx, actor, doc); err != nil {
				if errors.Is(err, domain.ErrConflict) {
					continue
				}
				return report, fmt.Errorf("doc %q: %w", doc.Title, err)
			}
			report.Docs++
		}

		if spec.wayfinder != nil {
			if err := seedWayfinder(ctx, uc, actor, project.ID, *spec.wayfinder, &report); err != nil {
				return report, err
			}
		}
	}

	if err := seedScenarios(ctx, uc, actor, &report); err != nil {
		return report, err
	}

	return report, nil
}

// seedWayfinder writes a work ticket, the map that plans it and the graph
// under the map. Keys resolve to ids as it goes, so a node can name a parent
// or blocker declared above it; the spec is ordered so that always holds.
func seedWayfinder(
	ctx context.Context,
	uc SeedUseCases,
	actor ports.Actor,
	project domain.ProjectID,
	spec wayfinderSpec,
	report *SeedReport,
) error {
	ids := make(map[string]domain.IssueID, len(spec.nodes)+1)

	for _, node := range append([]wayfinderNode{spec.root}, spec.nodes...) {
		in := node.issue
		in.ProjectID = project
		in.Kind = domain.IssueTicket

		if node.parent != "" {
			parent, ok := ids[node.parent]
			if !ok {
				return fmt.Errorf("wayfinder %q: parent %q is not written yet", node.key, node.parent)
			}
			in.ParentID = parent
		}

		for _, key := range node.dependsOn {
			blocker, ok := ids[key]
			if !ok {
				return fmt.Errorf("wayfinder %q: blocker %q is not written yet", node.key, key)
			}
			in.DependsOn = append(in.DependsOn, blocker)
		}

		created, err := uc.Issues.CreateIssue(ctx, actor, in)
		if err != nil {
			if !errors.Is(err, domain.ErrConflict) {
				return fmt.Errorf("wayfinder %q: %w", node.key, err)
			}
			// Already seeded. Its id still has to reach the nodes below that
			// name it as a parent or blocker, and its relations are
			// already written, so only the steps are worth revisiting.
			existing, err := uc.Issues.GetIssueBySlug(ctx, actor, project, in.Slug)
			if err != nil {
				return fmt.Errorf("wayfinder %q: %w", node.key, err)
			}
			ids[node.key] = existing.ID
			if err := seedSteps(ctx, uc, actor, project, existing.ID, node, report); err != nil {
				return err
			}
			continue
		}
		report.Tickets++
		ids[node.key] = created.ID

		for _, key := range node.relatedTo {
			other, ok := ids[key]
			if !ok {
				return fmt.Errorf("wayfinder %q: relation %q is not written yet", node.key, key)
			}
			if err := uc.Issues.LinkIssues(ctx, actor, created.ID, other, domain.LinkRelates); err != nil {
				return fmt.Errorf("wayfinder %q: relate to %q: %w", node.key, key, err)
			}
		}

		if err := seedSteps(ctx, uc, actor, project, created.ID, node, report); err != nil {
			return err
		}

		if err := seedLogs(ctx, uc, actor, project, created.ID, node, node.logs, report); err != nil {
			return err
		}

	}

	return nil
}

// seedSteps files the node's steps directly under its ticket. A step carries
// no slug of its own, so a re-run cannot tell one apart by conflict the way a
// wayfinder node can; it writes nothing when the ticket already has children
// instead.
func seedSteps(
	ctx context.Context,
	uc SeedUseCases,
	actor ports.Actor,
	project domain.ProjectID,
	ticket domain.IssueID,
	node wayfinderNode,
	report *SeedReport,
) error {
	if len(node.steps) == 0 {
		return nil
	}

	existing, err := uc.Issues.ListIssues(ctx, actor, project, domain.IssueFilter{ParentID: ticket})
	if err != nil {
		return fmt.Errorf("wayfinder %q: list steps: %w", node.key, err)
	}
	if len(existing) > 0 {
		return nil
	}

	for _, step := range node.steps {
		step.ProjectID = project
		step.ParentID = ticket
		if _, err := uc.Issues.CreateIssue(ctx, actor, step); err != nil {
			return fmt.Errorf("wayfinder %q: step %q: %w", node.key, step.Title, err)
		}
		report.Tickets++
	}

	return nil
}

func seedLogs(
	ctx context.Context,
	uc SeedUseCases,
	actor ports.Actor,
	project domain.ProjectID,
	ticket domain.IssueID,
	node wayfinderNode,
	logs []ports.WriteEntryInput,
	report *SeedReport,
) error {
	for i, log := range logs {
		log.ProjectID = project
		log.Kind = domain.EntryLog
		log.IssueID = ticket
		if log.Title == "" {
			log.Title = fmt.Sprintf("%s, note %d", node.issue.Title, i+1)
		}
		if _, err := uc.Entries.WriteEntry(ctx, actor, log); err != nil {
			return fmt.Errorf("wayfinder %q: work log: %w", node.key, err)
		}
		report.WorkLogs++
	}
	return nil
}

func findProjectBySlug(projects []domain.Project, slug string) (domain.Project, bool) {
	for _, p := range projects {
		if p.Slug == slug {
			return p, true
		}
	}
	return domain.Project{}, false
}
