package services_test

import (
	"context"
	"slices"
	"strings"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

type fakeSites struct {
	items map[string]domain.ProjectSite
}

var _ ports.ProjectSiteRepository = (*fakeSites)(nil)

func (r *fakeSites) ByHost(_ context.Context, host string) (domain.ProjectSite, error) {
	s, ok := r.items[host]
	if !ok {
		return domain.ProjectSite{}, domain.ErrNotFound
	}
	return s, nil
}

func (r *fakeSites) ListByProject(_ context.Context, project domain.ProjectID) ([]domain.ProjectSite, error) {
	out := []domain.ProjectSite{}
	for _, s := range r.items {
		if s.ProjectID == project {
			out = append(out, s)
		}
	}
	slices.SortFunc(out, func(a, b domain.ProjectSite) int { return strings.Compare(a.Host, b.Host) })
	return out, nil
}

func (r *fakeSites) Create(_ context.Context, s domain.ProjectSite) (domain.ProjectSite, error) {
	if _, ok := r.items[s.Host]; ok {
		return domain.ProjectSite{}, domain.ErrConflict
	}
	r.items[s.Host] = s
	return s, nil
}

func (r *fakeSites) Delete(_ context.Context, id domain.ProjectSiteID) error {
	for host, s := range r.items {
		if s.ID == id {
			delete(r.items, host)
			return nil
		}
	}
	return domain.ErrNotFound
}

type fakeFeedback struct {
	threads []domain.FeedbackThread
	docs    []domain.FeedbackDoc
}

var _ ports.FeedbackRepository = (*fakeFeedback)(nil)

func (r *fakeFeedback) index(widgetID string) int {
	return slices.IndexFunc(r.threads, func(t domain.FeedbackThread) bool { return t.WidgetID == widgetID })
}

func (r *fakeFeedback) messageTaken(widgetID string) bool {
	for _, t := range r.threads {
		if slices.ContainsFunc(t.Messages, func(m domain.FeedbackMessage) bool { return m.WidgetID == widgetID }) {
			return true
		}
	}
	return false
}

func (r *fakeFeedback) ListThreads(_ context.Context, project domain.ProjectID, host, page string) ([]domain.FeedbackThread, error) {
	out := []domain.FeedbackThread{}
	for _, t := range r.threads {
		if t.ProjectID == project && t.Host == host && t.Anchor.Page == page {
			out = append(out, t)
		}
	}
	return out, nil
}

func (r *fakeFeedback) ThreadByWidgetID(_ context.Context, widgetID string) (domain.FeedbackThread, error) {
	i := r.index(widgetID)
	if i < 0 {
		return domain.FeedbackThread{}, domain.ErrNotFound
	}
	return r.threads[i], nil
}

func (r *fakeFeedback) CreateThread(_ context.Context, t domain.FeedbackThread) (domain.FeedbackThread, error) {
	if r.index(t.WidgetID) >= 0 {
		return domain.FeedbackThread{}, domain.ErrConflict
	}
	for _, m := range t.Messages {
		if r.messageTaken(m.WidgetID) {
			return domain.FeedbackThread{}, domain.ErrConflict
		}
	}
	r.threads = append(r.threads, t)
	return t, nil
}

func (r *fakeFeedback) UpdateThread(_ context.Context, t domain.FeedbackThread) (domain.FeedbackThread, error) {
	i := slices.IndexFunc(r.threads, func(s domain.FeedbackThread) bool { return s.ID == t.ID })
	if i < 0 {
		return domain.FeedbackThread{}, domain.ErrNotFound
	}
	t.Messages = r.threads[i].Messages
	r.threads[i] = t
	return t, nil
}

func (r *fakeFeedback) DeleteThread(_ context.Context, id domain.FeedbackThreadID) error {
	before := len(r.threads)
	r.threads = slices.DeleteFunc(r.threads, func(t domain.FeedbackThread) bool { return t.ID == id })
	if len(r.threads) == before {
		return domain.ErrNotFound
	}
	return nil
}

func (r *fakeFeedback) AddMessage(_ context.Context, m domain.FeedbackMessage) (domain.FeedbackMessage, error) {
	if r.messageTaken(m.WidgetID) {
		return domain.FeedbackMessage{}, domain.ErrConflict
	}
	i := slices.IndexFunc(r.threads, func(t domain.FeedbackThread) bool { return t.ID == m.ThreadID })
	if i < 0 {
		return domain.FeedbackMessage{}, domain.ErrNotFound
	}
	r.threads[i].Messages = append(r.threads[i].Messages, m)
	return m, nil
}

func (r *fakeFeedback) DeleteMessage(_ context.Context, id domain.FeedbackMessageID) error {
	for i := range r.threads {
		before := len(r.threads[i].Messages)
		r.threads[i].Messages = slices.DeleteFunc(r.threads[i].Messages, func(m domain.FeedbackMessage) bool { return m.ID == id })
		if len(r.threads[i].Messages) < before {
			return nil
		}
	}
	return domain.ErrNotFound
}

func (r *fakeFeedback) docIndex(widgetID string) int {
	return slices.IndexFunc(r.docs, func(d domain.FeedbackDoc) bool { return d.WidgetID == widgetID })
}

func (r *fakeFeedback) ListDocs(_ context.Context, project domain.ProjectID, host, page string) ([]domain.FeedbackDoc, error) {
	out := []domain.FeedbackDoc{}
	for _, d := range r.docs {
		if d.ProjectID == project && d.Host == host && d.Anchor.Page == page {
			out = append(out, d)
		}
	}
	return out, nil
}

func (r *fakeFeedback) DocByWidgetID(_ context.Context, widgetID string) (domain.FeedbackDoc, error) {
	i := r.docIndex(widgetID)
	if i < 0 {
		return domain.FeedbackDoc{}, domain.ErrNotFound
	}
	return r.docs[i], nil
}

func (r *fakeFeedback) CreateDoc(_ context.Context, d domain.FeedbackDoc) (domain.FeedbackDoc, error) {
	if r.docIndex(d.WidgetID) >= 0 {
		return domain.FeedbackDoc{}, domain.ErrConflict
	}
	r.docs = append(r.docs, d)
	return d, nil
}

func (r *fakeFeedback) UpdateDoc(_ context.Context, d domain.FeedbackDoc) (domain.FeedbackDoc, error) {
	i := slices.IndexFunc(r.docs, func(s domain.FeedbackDoc) bool { return s.ID == d.ID })
	if i < 0 {
		return domain.FeedbackDoc{}, domain.ErrNotFound
	}
	d.Corrections = r.docs[i].Corrections
	r.docs[i] = d
	return d, nil
}

func (r *fakeFeedback) DeleteDoc(_ context.Context, id domain.FeedbackDocID) error {
	before := len(r.docs)
	r.docs = slices.DeleteFunc(r.docs, func(d domain.FeedbackDoc) bool { return d.ID == id })
	if len(r.docs) == before {
		return domain.ErrNotFound
	}
	return nil
}

func (r *fakeFeedback) AddCorrection(_ context.Context, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error) {
	for _, d := range r.docs {
		if slices.ContainsFunc(d.Corrections, func(x domain.FeedbackCorrection) bool { return x.WidgetID == c.WidgetID }) {
			return domain.FeedbackCorrection{}, domain.ErrConflict
		}
	}
	i := slices.IndexFunc(r.docs, func(d domain.FeedbackDoc) bool { return d.ID == c.DocID })
	if i < 0 {
		return domain.FeedbackCorrection{}, domain.ErrNotFound
	}
	r.docs[i].Corrections = append(r.docs[i].Corrections, c)
	return c, nil
}

func (r *fakeFeedback) UpdateCorrection(_ context.Context, c domain.FeedbackCorrection) (domain.FeedbackCorrection, error) {
	for i := range r.docs {
		for j := range r.docs[i].Corrections {
			if r.docs[i].Corrections[j].ID == c.ID {
				r.docs[i].Corrections[j] = c
				return c, nil
			}
		}
	}
	return domain.FeedbackCorrection{}, domain.ErrNotFound
}

func (r *fakeFeedback) DeleteCorrection(_ context.Context, id domain.FeedbackCorrectionID) error {
	for i := range r.docs {
		before := len(r.docs[i].Corrections)
		r.docs[i].Corrections = slices.DeleteFunc(r.docs[i].Corrections, func(c domain.FeedbackCorrection) bool { return c.ID == id })
		if len(r.docs[i].Corrections) < before {
			return nil
		}
	}
	return domain.ErrNotFound
}

func (r *fakeFeedback) ListProjectThreads(_ context.Context, project domain.ProjectID, includeDismissed bool) ([]domain.FeedbackThread, error) {
	out := []domain.FeedbackThread{}
	for _, t := range r.threads {
		if t.ProjectID == project && (includeDismissed || t.Status != domain.FeedbackDismissed) {
			out = append(out, t)
		}
	}
	slices.SortFunc(out, func(a, b domain.FeedbackThread) int { return int(b.CreatedMs - a.CreatedMs) })
	return out, nil
}

func (r *fakeFeedback) ListProjectDocs(_ context.Context, project domain.ProjectID, includeDismissed bool) ([]domain.FeedbackDoc, error) {
	out := []domain.FeedbackDoc{}
	for _, d := range r.docs {
		if d.ProjectID == project && (includeDismissed || d.Status != domain.FeedbackDismissed) {
			out = append(out, d)
		}
	}
	slices.SortFunc(out, func(a, b domain.FeedbackDoc) int { return int(b.CreatedMs - a.CreatedMs) })
	return out, nil
}
