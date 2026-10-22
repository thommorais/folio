package ports

import (
	"context"

	"folio/desktop/internal/domain"
)

type TicketRepository interface {
	CreateTicket(context.Context, string, domain.IssueEdit) (string, error)
	PatchIssue(context.Context, string, domain.IssuePatch) error
	EditIssue(context.Context, string, domain.IssueEdit) error
	DeleteIssue(context.Context, string) error
	CreateResolution(context.Context, string, string, string) (string, error)
	DeleteEntry(context.Context, string) error
	Shares(context.Context, string) ([]domain.ShareLink, error)
	CreateShare(context.Context, string, string) (domain.ShareLink, error)
	CreatePlanShare(context.Context, string, string) (domain.ShareLink, error)
	RevokeShare(context.Context, string) error
	ShareURL(string) string
}

type TicketUseCase interface {
	CreateTicket(context.Context, string, domain.IssueEdit) (string, error)
	SetStatus(context.Context, domain.Issue, domain.IssueStatus, int) error
	Resolve(context.Context, domain.Issue, string, string, domain.IssueStatus) error
	EditIssue(context.Context, string, domain.IssueEdit) error
	ArchiveIssue(context.Context, string, bool) error
	DeleteIssue(context.Context, string) error
	Shares(context.Context, string, string) ([]domain.ShareLink, error)
	PlanShares(context.Context, string, string) ([]domain.ShareLink, error)
	CreateShare(context.Context, string, string) (domain.ShareLink, error)
	CreatePlanShare(context.Context, string, string) (domain.ShareLink, error)
	RevokeShare(context.Context, string) error
	ShareURL(string) string
}
