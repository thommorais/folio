package remote

import (
	"context"
	"net/http"
	"net/url"
	"strconv"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.ContentRepository = (*Client)(nil)

type issueView struct {
	ID              string   `json:"id"`
	ProjectID       string   `json:"project_id"`
	ParentID        string   `json:"parent_id"`
	PlanID          string   `json:"plan_id"`
	Slug            string   `json:"slug"`
	Title           string   `json:"title"`
	Body            string   `json:"body"`
	Status          string   `json:"status"`
	Priority        string   `json:"priority"`
	Size            int      `json:"size"`
	Tags            []string `json:"tags"`
	Wayfinder       string   `json:"wayfinder"`
	ExternalRef     string   `json:"external_ref"`
	Resolution      string   `json:"resolution"`
	ResolutionEntry string   `json:"resolution_entry_id"`
	DependsOn       []string `json:"depends_on"`
	RelatedTo       []string `json:"related_to"`
	Blocked         bool     `json:"blocked"`
	Archived        bool     `json:"archived"`
	CreatedAt       string   `json:"created_at"`
	UpdatedAt       string   `json:"updated_at"`
}

type entryView struct {
	ID          string   `json:"id"`
	Kind        string   `json:"kind"`
	ProjectID   string   `json:"project_id"`
	IssueID     string   `json:"issue_id"`
	PlanID      string   `json:"plan_id"`
	Slug        string   `json:"slug"`
	Title       string   `json:"title"`
	Body        string   `json:"body"`
	Branch      string   `json:"branch"`
	PR          string   `json:"pr"`
	ExternalRef string   `json:"external_ref"`
	Tags        []string `json:"tags"`
	CreatedAt   string   `json:"created_at"`
	UpdatedAt   string   `json:"updated_at"`
}

type planView struct {
	ID        string   `json:"id"`
	ProjectID string   `json:"project_id"`
	IssueID   string   `json:"issue_id"`
	Title     string   `json:"title"`
	Goal      string   `json:"goal"`
	Status    string   `json:"status"`
	Tags      []string `json:"tags"`
	Progress  struct {
		Total   int `json:"total"`
		Done    int `json:"done"`
		Percent int `json:"percent"`
	} `json:"progress"`
	CreatedAt string `json:"created_at"`
	UpdatedAt string `json:"updated_at"`
}

func projectPath(projectID, collection string, query url.Values) string {
	path := "/api/folio/projects/" + url.PathEscape(projectID) + "/" + collection
	if len(query) > 0 {
		path += "?" + query.Encode()
	}
	return path
}

func (c *Client) Issues(ctx context.Context, projectID string, limit int, archived bool) ([]domain.Issue, error) {
	var body struct {
		Issues []issueView `json:"issues"`
	}
	query := url.Values{"limit": {strconv.Itoa(limit)}}
	if archived {
		query.Set("archived", "only")
	}
	if err := c.do(ctx, http.MethodGet, projectPath(projectID, "issues", query), nil, &body); err != nil {
		return nil, err
	}

	issues := make([]domain.Issue, len(body.Issues))
	for i, v := range body.Issues {
		issues[i] = domain.Issue{
			ID: v.ID, ProjectID: v.ProjectID, ParentID: v.ParentID, PlanID: v.PlanID,
			Slug: v.Slug, Title: v.Title, Body: v.Body,
			Status: domain.IssueStatus(v.Status), Priority: domain.Priority(v.Priority), Size: v.Size,
			Tags: v.Tags, Wayfinder: v.Wayfinder, ExternalRef: v.ExternalRef,
			Resolution: v.Resolution, ResolutionEntry: v.ResolutionEntry,
			DependsOn: v.DependsOn, RelatedTo: v.RelatedTo, Blocked: v.Blocked, Archived: v.Archived,
			CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt),
		}
	}
	return issues, nil
}

func (c *Client) Entries(ctx context.Context, projectID string, filter domain.EntryFilter) ([]domain.Entry, error) {
	var body struct {
		Entries []entryView `json:"entries"`
	}
	query := url.Values{}
	if filter.Kind != "" {
		query.Set("kind", string(filter.Kind))
	}
	if filter.IssueID != "" {
		query.Set("issue_id", filter.IssueID)
	}
	if filter.PlanID != "" {
		query.Set("plan_id", filter.PlanID)
	}
	if filter.Limit > 0 {
		query.Set("limit", strconv.Itoa(filter.Limit))
	}
	if err := c.do(ctx, http.MethodGet, projectPath(projectID, "entries", query), nil, &body); err != nil {
		return nil, err
	}

	entries := make([]domain.Entry, len(body.Entries))
	for i, v := range body.Entries {
		entries[i] = domain.Entry{
			ID: v.ID, Kind: domain.EntryKind(v.Kind), ProjectID: v.ProjectID, IssueID: v.IssueID, PlanID: v.PlanID,
			Slug: v.Slug, Title: v.Title, Body: v.Body, Branch: v.Branch, PR: v.PR, ExternalRef: v.ExternalRef,
			Tags: v.Tags, CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt),
		}
	}
	return entries, nil
}

func (c *Client) Plans(ctx context.Context, projectID string, limit int) ([]domain.Plan, error) {
	var body struct {
		Plans []planView `json:"plans"`
	}
	query := url.Values{"limit": {strconv.Itoa(limit)}}
	if err := c.do(ctx, http.MethodGet, projectPath(projectID, "plans", query), nil, &body); err != nil {
		return nil, err
	}

	plans := make([]domain.Plan, len(body.Plans))
	for i, v := range body.Plans {
		plans[i] = domain.Plan{
			ID: v.ID, ProjectID: v.ProjectID, IssueID: v.IssueID, Title: v.Title, Goal: v.Goal,
			Status: v.Status, Tags: v.Tags,
			Progress:  domain.Progress{Total: v.Progress.Total, Done: v.Progress.Done, Percent: v.Progress.Percent},
			CreatedAt: parseTime(v.CreatedAt), UpdatedAt: parseTime(v.UpdatedAt),
		}
	}
	return plans, nil
}
