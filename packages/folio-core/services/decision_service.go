package services

import (
	"context"
	"slices"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
	"folio/folio-core/ports"
)

type DecisionService struct {
	repo  ports.DecisionRepository
	guard ports.Guard
	clock ports.Clock
	ids   ports.IDGenerator
	log   ports.Logger
}

func NewDecisionService(repo ports.DecisionRepository, guard ports.Guard, clock ports.Clock, ids ports.IDGenerator, log ports.Logger) *DecisionService {
	return &DecisionService{repo: repo, guard: guard, clock: clock, ids: ids, log: log}
}

var _ ports.DecisionUseCase = (*DecisionService)(nil)

func (s *DecisionService) ListDecisions(ctx context.Context, actor ports.Actor, project domain.ProjectID, f domain.DecisionFilter) ([]domain.Decision, error) {
	if _, err := s.guard.EnsureRead(ctx, actor, project); err != nil {
		return nil, err
	}
	f.Limit = clampLimit(f.Limit)
	return s.repo.List(ctx, project, f)
}

func (s *DecisionService) GetDecision(ctx context.Context, actor ports.Actor, project domain.ProjectID, number int) (domain.Decision, error) {
	if _, err := s.guard.EnsureRead(ctx, actor, project); err != nil {
		return domain.Decision{}, err
	}
	return s.repo.GetByNumber(ctx, project, number)
}

func (s *DecisionService) DecisionHistory(ctx context.Context, actor ports.Actor, project domain.ProjectID, number int) ([]domain.DecisionVersion, error) {
	d, err := s.GetDecision(ctx, actor, project, number)
	if err != nil {
		return nil, err
	}
	return s.repo.Versions(ctx, d.ID)
}

func (s *DecisionService) writable(ctx context.Context, actor ports.Actor, project domain.ProjectID, number int) (domain.Decision, error) {
	if _, err := s.guard.EnsureWrite(ctx, actor, project); err != nil {
		return domain.Decision{}, err
	}
	return s.repo.GetByNumber(ctx, project, number)
}

func (s *DecisionService) ReviseDecision(ctx context.Context, actor ports.Actor, project domain.ProjectID, number int, content domain.DecisionContent) (domain.Decision, error) {
	d, err := s.writable(ctx, actor, project, number)
	if err != nil {
		return domain.Decision{}, err
	}
	next, version, err := rules.ReviseDecision(d, content, actor.UserID, s.clock.Now())
	if err != nil {
		return domain.Decision{}, err
	}
	return s.repo.Update(ctx, next, version)
}

func (s *DecisionService) DecideDecision(ctx context.Context, actor ports.Actor, project domain.ProjectID, number int, to domain.DecisionStatus) (domain.Decision, error) {
	d, err := s.writable(ctx, actor, project, number)
	if err != nil {
		return domain.Decision{}, err
	}
	now := s.clock.Now()
	next, version, err := rules.DecideDecision(d, to, actor.UserID, now)
	if err != nil {
		return domain.Decision{}, err
	}
	if to != domain.DecisionAccepted || d.Supersedes == "" {
		return s.repo.Update(ctx, next, version)
	}
	old, err := s.repo.GetByID(ctx, d.Supersedes)
	if err != nil {
		return domain.Decision{}, err
	}
	gone, oldVersion, err := rules.SupersedeDecision(old, next, actor.UserID, now)
	if err != nil {
		return domain.Decision{}, err
	}
	if err := s.repo.Supersede(ctx, next, version, gone, oldVersion); err != nil {
		return domain.Decision{}, err
	}
	return next, nil
}

func (s *DecisionService) SupersedeDecision(ctx context.Context, actor ports.Actor, project domain.ProjectID, number int) (domain.Decision, error) {
	old, err := s.writable(ctx, actor, project, number)
	if err != nil {
		return domain.Decision{}, err
	}
	if err := rules.CanTransitionDecision(old.Status, domain.DecisionSuperseded); err != nil {
		return domain.Decision{}, err
	}
	existing, err := s.repo.List(ctx, project, domain.DecisionFilter{})
	if err != nil {
		return domain.Decision{}, err
	}
	taken := make(map[string]bool, len(existing))
	for _, d := range existing {
		taken[d.Slug] = true
	}
	now := s.clock.Now()
	content := old.Content
	content.Options = slices.Clone(old.Content.Options)
	replacement := domain.Decision{
		ID:         domain.DecisionID(s.ids.NewID()),
		ProjectID:  project,
		Slug:       rules.UniqueSlug(old.Slug, "decision", taken),
		Status:     domain.DecisionProposed,
		Version:    1,
		Content:    content,
		Supersedes: old.ID,
		CreatedBy:  actor.UserID,
		CreatedAt:  now,
		UpdatedAt:  now,
	}
	if err := rules.ValidateSlug("slug", replacement.Slug); err != nil {
		return domain.Decision{}, err
	}
	return s.repo.Create(ctx, replacement)
}
