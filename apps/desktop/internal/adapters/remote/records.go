package remote

import (
	"context"
	"fmt"
	"net/http"
	"net/url"
	"strconv"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.RecordRepository = (*Client)(nil)

func (v issueView) model() domain.Issue {
	return domain.Issue{ID: v.ID, ProjectID: v.ProjectID, ParentID: v.ParentID, PlanID: v.PlanID, Assignee: v.Assignee, Slug: v.Slug, Title: v.Title, Body: v.Body, Status: domain.IssueStatus(v.Status), Priority: domain.Priority(v.Priority), Size: v.Size, Tags: v.Tags, Wayfinder: v.Wayfinder, ExternalRef: v.ExternalRef, Resolution: v.Resolution, ResolutionEntry: v.ResolutionEntry, DependsOn: v.DependsOn, RelatedTo: v.RelatedTo, Blocked: v.Blocked, Archived: v.Archived, CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt)}
}

func (c *Client) Shared(ctx context.Context, token string) (domain.Shared, error) {
	var wire struct {
		Kind    string      `json:"kind"`
		Label   string      `json:"label"`
		Plan    planView    `json:"plan"`
		Tickets []issueView `json:"tickets"`
		Brief   struct {
			Issue    issueView   `json:"issue"`
			Children []issueView `json:"children"`
			Plans    []planView  `json:"plans"`
			Docs     []entryView `json:"docs"`
			Journal  []entryView `json:"journal"`
		} `json:"brief"`
	}
	if err := c.send(ctx, http.MethodGet, "/api/share/"+url.PathEscape(token), "", nil, &wire); err != nil {
		return domain.Shared{}, err
	}
	if wire.Kind != "issue" && wire.Kind != "plan" {
		return domain.Shared{}, fmt.Errorf("the server sent an unexpected shared item")
	}
	result := domain.Shared{Kind: wire.Kind, Label: wire.Label}
	if wire.Kind == "issue" {
		result.Issue = wire.Brief.Issue.model()
		for _, t := range wire.Brief.Children {
			result.Tickets = append(result.Tickets, t.model())
		}
		for _, p := range wire.Brief.Plans {
			result.Plans = append(result.Plans, p.model())
		}
		for _, e := range wire.Brief.Docs {
			result.Docs = append(result.Docs, e.model())
		}
		for _, e := range wire.Brief.Journal {
			result.Journal = append(result.Journal, e.model())
		}
	} else {
		result.Plan = wire.Plan.model()
		for _, t := range wire.Tickets {
			result.Tickets = append(result.Tickets, t.model())
		}
	}
	return result, nil
}

func (v planView) model() domain.Plan {
	return domain.Plan{ID: v.ID, ProjectID: v.ProjectID, IssueID: v.IssueID, Title: v.Title, Goal: v.Goal, Status: v.Status, Tags: v.Tags, Progress: domain.Progress{Total: v.Progress.Total, Done: v.Progress.Done, Percent: v.Progress.Percent}, CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt)}
}

func (v entryView) model() domain.Entry {
	return domain.Entry{ID: v.ID, Kind: domain.EntryKind(v.Kind), ProjectID: v.ProjectID, IssueID: v.IssueID, PlanID: v.PlanID, Slug: v.Slug, Title: v.Title, Body: v.Body, Branch: v.Branch, PR: v.PR, ExternalRef: v.ExternalRef, Tags: v.Tags, CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt)}
}

func (c *Client) Plan(ctx context.Context, id string) (domain.Plan, error) {
	var result planView
	err := c.do(ctx, http.MethodGet, "/api/folio/plans/"+url.PathEscape(id), nil, &result)
	return result.model(), err
}

func (c *Client) Entry(ctx context.Context, id string) (domain.Entry, error) {
	var result entryView
	err := c.do(ctx, http.MethodGet, "/api/folio/entries/"+url.PathEscape(id), nil, &result)
	return result.model(), err
}

func (c *Client) EntryBySlug(ctx context.Context, project, slug string) (domain.Entry, error) {
	var result entryView
	err := c.do(ctx, http.MethodGet, projectPath(project, "entries", nil)+"/"+url.PathEscape(slug), nil, &result)
	return result.model(), err
}

type knowledgeView struct {
	ID        string   `json:"id"`
	Slug      string   `json:"slug"`
	Title     string   `json:"title"`
	Body      string   `json:"body"`
	Tags      []string `json:"tags"`
	CreatedAt string   `json:"created_at"`
	UpdatedAt string   `json:"updated_at"`
}

func (v knowledgeView) model() domain.Knowledge {
	return domain.Knowledge{ID: v.ID, Slug: v.Slug, Title: v.Title, Body: v.Body, Tags: v.Tags, CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt)}
}

func (c *Client) Knowledge(ctx context.Context, term string, limit int) ([]domain.Knowledge, error) {
	query := url.Values{"limit": {strconv.Itoa(limit)}}
	if term != "" {
		query.Set("q", term)
	}
	var result struct {
		Notes []knowledgeView `json:"knowledge"`
	}
	if err := c.do(ctx, http.MethodGet, "/api/folio/knowledge?"+query.Encode(), nil, &result); err != nil {
		return nil, err
	}
	notes := make([]domain.Knowledge, len(result.Notes))
	for i, n := range result.Notes {
		notes[i] = n.model()
	}
	return notes, nil
}

func (c *Client) Note(ctx context.Context, ref string) (domain.Knowledge, error) {
	var result knowledgeView
	err := c.do(ctx, http.MethodGet, "/api/folio/knowledge/"+url.PathEscape(ref), nil, &result)
	return result.model(), err
}

func (c *Client) Search(ctx context.Context, term string, limit int) ([]domain.SearchHit, error) {
	query := url.Values{"q": {term}, "kind": {"knowledge,ticket,plan,doc,journal"}, "limit": {strconv.Itoa(limit)}}
	var result struct {
		Hits []domain.SearchHit `json:"hits"`
	}
	err := c.do(ctx, http.MethodGet, "/api/folio/search?"+query.Encode(), nil, &result)
	return result.Hits, err
}
