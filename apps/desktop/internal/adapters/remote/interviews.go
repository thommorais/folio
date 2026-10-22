package remote

import (
	"context"
	"net/http"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

var _ ports.InterviewRepository = (*Client)(nil)

func (c *Client) CurrentInterview(ctx context.Context, id string) (domain.Interview, error) {
	var wire struct {
		ID          string                `json:"id"`
		IssueID     string                `json:"issue_id"`
		ProjectID   string                `json:"project_id"`
		Topic       string                `json:"topic"`
		State       domain.InterviewState `json:"state"`
		AgentStatus string                `json:"agent_status"`
		AgentSince  string                `json:"agent_since"`
		Handled     int                   `json:"handled"`
		FinishedAt  string                `json:"finished_at"`
		UpdatedAt   string                `json:"updated_at"`
	}
	if err := c.do(ctx, http.MethodGet, issuePath(id)+"/interview", nil, &wire); err != nil {
		return domain.Interview{}, err
	}
	i := domain.Interview{ID: wire.ID, IssueID: wire.IssueID, ProjectID: wire.ProjectID, Topic: wire.Topic, State: wire.State, AgentStatus: wire.AgentStatus, AgentSince: parseTime(wire.AgentSince), Handled: wire.Handled, UpdatedAt: parseTime(wire.UpdatedAt)}
	if wire.FinishedAt != "" {
		at := parseTime(wire.FinishedAt)
		i.FinishedAt = &at
	}
	return i, nil
}
func (c *Client) SendInterview(ctx context.Context, id string, actions []domain.InterviewAction) (domain.InterviewSend, error) {
	var result domain.InterviewSend
	err := c.do(ctx, http.MethodPost, issuePath(id)+"/interview/sends", map[string]any{"actions": actions}, &result)
	return result, err
}
