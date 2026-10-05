package services

import (
	"context"
	"strings"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
	"folio/folio-core/ports"
)

type CycleService struct {
	repo    ports.CycleRepository
	issues ports.IssueRepository
	guard   ports.Guard
	clock   ports.Clock
	ids     ports.IDGenerator
	log     ports.Logger
}

func NewCycleService(repo ports.CycleRepository, issues ports.IssueRepository, guard ports.Guard, clock ports.Clock, ids ports.IDGenerator, log ports.Logger) *CycleService {
	return &CycleService{repo: repo, issues: issues, guard: guard, clock: clock, ids: ids, log: log}
}

var _ ports.CycleUseCase = (*CycleService)(nil)

func (s *CycleService) ListCycles(ctx context.Context, actor ports.Actor, ticket domain.IssueID) ([]domain.Cycle, error) {
	owner, err := s.issues.GetByID(ctx, ticket)
	if err != nil {
		return nil, err
	}
	if _, err := s.guard.EnsureRead(ctx, actor, owner.ProjectID); err != nil {
		return nil, err
	}
	cycles, err := s.repo.ListByIssue(ctx, ticket)
	if err != nil {
		return nil, err
	}
	if cycles == nil {
		cycles = []domain.Cycle{}
	}
	return cycles, nil
}

func (s *CycleService) OpenCycle(ctx context.Context, actor ports.Actor, ticket domain.IssueID) (domain.Cycle, error) {
	owner, err := s.issues.GetByID(ctx, ticket)
	if err != nil {
		return domain.Cycle{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, owner.ProjectID); err != nil {
		return domain.Cycle{}, err
	}
	if err := rules.CheckCycleOwner(owner); err != nil {
		return domain.Cycle{}, err
	}
	existing, err := s.repo.ListByIssue(ctx, ticket)
	if err != nil {
		return domain.Cycle{}, err
	}
	if current, ok := rules.CurrentCycle(existing); ok && !current.IsClosed() {
		return domain.Cycle{}, domain.ErrConflict
	}

	now := s.clock.Now()
	cycle := domain.Cycle{
		ID:        domain.CycleID(s.ids.NewID()),
		ProjectID: owner.ProjectID,
		IssueID:  ticket,
		Ordinal:   rules.NextOrdinal(existing),
		Phase:     domain.PhasePlan,
		CreatedBy: actor.UserID,
		CreatedAt: now,
		UpdatedAt: now,
	}
	if err := rules.ValidateCycle(cycle); err != nil {
		return domain.Cycle{}, err
	}
	return s.repo.Create(ctx, cycle)
}

func (s *CycleService) AdvancePhase(ctx context.Context, actor ports.Actor, id domain.CycleID, phase domain.Phase) (domain.Cycle, error) {
	cycle, err := s.repo.GetByID(ctx, id)
	if err != nil {
		return domain.Cycle{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, cycle.ProjectID); err != nil {
		return domain.Cycle{}, err
	}
	if cycle.IsClosed() {
		return domain.Cycle{}, domain.Invalid("phase", "a resolved cycle cannot advance; open the next one")
	}
	if err := rules.CanTransitionPhase(cycle.Phase, phase); err != nil {
		return domain.Cycle{}, err
	}
	leavesPlan := rules.HeldByMap(cycle) && phase != domain.PhasePlan
	if rules.HeldByMap(cycle) {
		children, err := s.issues.ListByParent(ctx, cycle.MapID)
		if err != nil {
			return domain.Cycle{}, err
		}
		children = liveIssues(children)
		if err := rules.CheckPlanClear(cycle, phase, children); err != nil {
			return domain.Cycle{}, err
		}
	}
	cycle.Phase = phase
	cycle.UpdatedAt = s.clock.Now()
	if err := rules.ValidateCycle(cycle); err != nil {
		return domain.Cycle{}, err
	}
	saved, err := s.repo.Update(ctx, cycle)
	if err != nil {
		return domain.Cycle{}, err
	}
	if leavesPlan {
		s.closeMap(ctx, saved.MapID)
	}
	return saved, nil
}

func (s *CycleService) closeMap(ctx context.Context, mapID domain.IssueID) {
	theMap, err := s.issues.GetByID(ctx, mapID)
	if err != nil {
		s.log.Warn("map not closed", map[string]any{"map": string(mapID), "error": err.Error()})
		return
	}
	if theMap.Status.IsTerminal() {
		return
	}
	own, err := s.repo.ListByIssue(ctx, theMap.ID)
	if err != nil {
		s.log.Warn("map not closed", map[string]any{"map": string(mapID), "error": err.Error()})
		return
	}
	if rules.CheckClosableIssue(domain.IssueDone, own) != nil {
		return
	}
	children, err := s.issues.ListByParent(ctx, theMap.ID)
	if err != nil {
		s.log.Warn("map not closed", map[string]any{"map": string(mapID), "error": err.Error()})
		return
	}
	if rules.CheckChildrenClosed(domain.IssueDone, liveIssues(children)) != nil {
		return
	}
	theMap.Status = domain.IssueDone
	theMap.UpdatedAt = s.clock.Now()
	if _, err := s.issues.Update(ctx, theMap); err != nil {
		s.log.Warn("map not closed", map[string]any{"map": string(mapID), "error": err.Error()})
	}
}

func (s *CycleService) ResolveCycle(ctx context.Context, actor ports.Actor, id domain.CycleID, resolution string) (domain.Cycle, error) {
	cycle, err := s.repo.GetByID(ctx, id)
	if err != nil {
		return domain.Cycle{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, cycle.ProjectID); err != nil {
		return domain.Cycle{}, err
	}
	if strings.TrimSpace(resolution) == "" {
		return domain.Cycle{}, domain.Invalid("resolution", "is required")
	}
	if rules.HeldByMap(cycle) {
		children, err := s.issues.ListByParent(ctx, cycle.MapID)
		if err != nil {
			return domain.Cycle{}, err
		}
		children = liveIssues(children)
		if err := rules.CheckResolvableCycle(cycle, children); err != nil {
			return domain.Cycle{}, err
		}
	}

	now := s.clock.Now()
	cycle.Resolution = strings.TrimSpace(resolution)
	cycle.UpdatedAt = now
	if !cycle.IsClosed() {
		cycle.ClosedAt = &now
	}
	if err := rules.ValidateCycle(cycle); err != nil {
		return domain.Cycle{}, err
	}
	return s.repo.Update(ctx, cycle)
}

func (s *CycleService) SetCycleMap(ctx context.Context, actor ports.Actor, id domain.CycleID, mapID domain.IssueID) (domain.Cycle, error) {
	cycle, err := s.repo.GetByID(ctx, id)
	if err != nil {
		return domain.Cycle{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, cycle.ProjectID); err != nil {
		return domain.Cycle{}, err
	}
	found, err := s.issues.GetByID(ctx, mapID)
	if err != nil {
		if notFound(err) {
			return domain.Cycle{}, domain.Invalid("map", "does not exist")
		}
		return domain.Cycle{}, err
	}
	if err := rules.CheckCycleMap(cycle, found); err != nil {
		return domain.Cycle{}, err
	}
	links, err := s.issues.LinksOfProject(ctx, cycle.ProjectID)
	if err != nil {
		return domain.Cycle{}, err
	}
	if err := rules.CheckMapNotAbove(cycle, mapID, links); err != nil {
		return domain.Cycle{}, err
	}
	cycle.MapID = mapID
	cycle.UpdatedAt = s.clock.Now()
	return s.repo.Update(ctx, cycle)
}

func (s *CycleService) CurrentCycle(ctx context.Context, actor ports.Actor, ticket domain.IssueID) (domain.Cycle, error) {
	cycles, err := s.ListCycles(ctx, actor, ticket)
	if err != nil {
		return domain.Cycle{}, err
	}
	current, ok := rules.CurrentCycle(cycles)
	if !ok {
		return domain.Cycle{}, domain.ErrNotFound
	}
	return current, nil
}

func (s *CycleService) NextPhase(ctx context.Context, actor ports.Actor, id domain.CycleID) (domain.Cycle, error) {
	cycle, err := s.repo.GetByID(ctx, id)
	if err != nil {
		return domain.Cycle{}, err
	}
	if _, err := s.guard.EnsureWrite(ctx, actor, cycle.ProjectID); err != nil {
		return domain.Cycle{}, err
	}
	next, err := rules.NextPhase(cycle.Phase)
	if err != nil {
		return domain.Cycle{}, err
	}
	return s.AdvancePhase(ctx, actor, id, next)
}
