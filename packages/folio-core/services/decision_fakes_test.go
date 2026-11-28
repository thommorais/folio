package services_test

import (
	"context"
	"sort"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

type fakeDecisions struct {
	items    map[domain.DecisionID]domain.Decision
	versions map[domain.DecisionID][]domain.DecisionVersion
}

func newFakeDecisions() *fakeDecisions {
	return &fakeDecisions{items: map[domain.DecisionID]domain.Decision{}, versions: map[domain.DecisionID][]domain.DecisionVersion{}}
}

var _ ports.DecisionRepository = (*fakeDecisions)(nil)

func (r *fakeDecisions) Create(_ context.Context, d domain.Decision) (domain.Decision, error) {
	last := 0
	for _, existing := range r.items {
		if existing.ProjectID == d.ProjectID && existing.Number > last {
			last = existing.Number
		}
	}
	d.Number, d.Version = last+1, 1
	r.items[d.ID] = d
	r.versions[d.ID] = []domain.DecisionVersion{{DecisionID: d.ID, Version: 1, Status: d.Status, Content: d.Content, Author: d.CreatedBy, CreatedAt: d.CreatedAt}}
	return d, nil
}

func (r *fakeDecisions) GetByID(_ context.Context, id domain.DecisionID) (domain.Decision, error) {
	d, ok := r.items[id]
	if !ok {
		return domain.Decision{}, domain.ErrNotFound
	}
	return d, nil
}

func (r *fakeDecisions) GetByNumber(_ context.Context, project domain.ProjectID, number int) (domain.Decision, error) {
	for _, d := range r.items {
		if d.ProjectID == project && d.Number == number {
			return d, nil
		}
	}
	return domain.Decision{}, domain.ErrNotFound
}

func (r *fakeDecisions) List(_ context.Context, project domain.ProjectID, f domain.DecisionFilter) ([]domain.Decision, error) {
	out := []domain.Decision{}
	for _, d := range r.items {
		if d.ProjectID == project && (f.Status == "" || d.Status == f.Status) {
			out = append(out, d)
		}
	}
	sort.Slice(out, func(a, b int) bool { return out[a].Number < out[b].Number })
	return out, nil
}

func (r *fakeDecisions) Update(_ context.Context, d domain.Decision, v domain.DecisionVersion) (domain.Decision, error) {
	stored, ok := r.items[d.ID]
	if !ok {
		return domain.Decision{}, domain.ErrNotFound
	}
	if stored.Version != d.Version-1 {
		return domain.Decision{}, domain.ErrConflict
	}
	r.items[d.ID] = d
	r.versions[d.ID] = append(r.versions[d.ID], v)
	return d, nil
}

func (r *fakeDecisions) Supersede(ctx context.Context, replacement domain.Decision, rv domain.DecisionVersion, old domain.Decision, ov domain.DecisionVersion) error {
	if _, err := r.Update(ctx, replacement, rv); err != nil {
		return err
	}
	_, err := r.Update(ctx, old, ov)
	return err
}

func (r *fakeDecisions) Versions(_ context.Context, id domain.DecisionID) ([]domain.DecisionVersion, error) {
	return r.versions[id], nil
}
