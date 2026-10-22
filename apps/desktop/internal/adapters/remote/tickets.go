package remote

import (
	"context"
	"fmt"
	"net/http"
	"net/url"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.TicketRepository = (*Client)(nil)

func issuePath(id string) string { return "/api/folio/issues/" + url.PathEscape(id) }

func (c *Client) CreateTicket(ctx context.Context, project string, input domain.IssueEdit) (string, error) {
	body := struct {
		Kind     string          `json:"kind"`
		Title    string          `json:"title"`
		Body     string          `json:"body,omitempty"`
		Priority domain.Priority `json:"priority"`
		Size     int             `json:"size,omitempty"`
	}{"ticket", input.Title, input.Body, input.Priority, input.Size}
	var result struct {
		Slug string `json:"slug"`
	}
	if err := c.do(ctx, http.MethodPost, projectPath(project, "issues", nil), body, &result); err != nil {
		return "", err
	}
	if result.Slug == "" {
		return "", fmt.Errorf("the server sent an unexpected answer")
	}
	return result.Slug, nil
}

func (c *Client) PatchIssue(ctx context.Context, id string, patch domain.IssuePatch) error {
	return c.do(ctx, http.MethodPatch, issuePath(id), patch, nil)
}

func (c *Client) EditIssue(ctx context.Context, id string, edit domain.IssueEdit) error {
	return c.do(ctx, http.MethodPatch, issuePath(id), edit, nil)
}

func (c *Client) DeleteIssue(ctx context.Context, id string) error {
	return c.do(ctx, http.MethodDelete, issuePath(id), nil, nil)
}

func (c *Client) CreateResolution(ctx context.Context, project, issue, detail string) (string, error) {
	var result struct {
		ID string `json:"id"`
	}
	body := map[string]string{"kind": "resolution", "issue_id": issue, "body": detail}
	if err := c.do(ctx, http.MethodPost, projectPath(project, "entries", nil), body, &result); err != nil {
		return "", err
	}
	if result.ID == "" {
		return "", fmt.Errorf("the server sent an unexpected answer")
	}
	return result.ID, nil
}

func (c *Client) DeleteEntry(ctx context.Context, id string) error {
	return c.do(ctx, http.MethodDelete, "/api/folio/entries/"+url.PathEscape(id), nil, nil)
}

func (c *Client) Shares(ctx context.Context, project string) ([]domain.ShareLink, error) {
	var result struct {
		Shares []domain.ShareLink `json:"shares"`
	}
	err := c.do(ctx, http.MethodGet, projectPath(project, "shares", nil), nil, &result)
	return result.Shares, err
}

func (c *Client) CreateShare(ctx context.Context, id, label string) (domain.ShareLink, error) {
	var result domain.ShareLink
	err := c.do(ctx, http.MethodPost, issuePath(id)+"/shares", map[string]string{"label": label}, &result)
	return result, err
}

func (c *Client) RevokeShare(ctx context.Context, id string) error {
	return c.do(ctx, http.MethodDelete, "/api/folio/shares/"+url.PathEscape(id), nil, nil)
}

func (c *Client) CreatePlanShare(ctx context.Context, id, label string) (domain.ShareLink, error) {
	var result domain.ShareLink
	err := c.do(ctx, http.MethodPost, "/api/folio/plans/"+url.PathEscape(id)+"/shares", map[string]string{"label": label}, &result)
	return result, err
}

func (c *Client) ShareURL(token string) string { return c.webURL + "/share/" + url.PathEscape(token) }
