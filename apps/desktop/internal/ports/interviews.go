package ports

import (
	"context"
	"folio/desktop/internal/domain"
)

type InterviewRepository interface {
	CurrentInterview(context.Context, string) (domain.Interview, error)
	SendInterview(context.Context, string, []domain.InterviewAction) (domain.InterviewSend, error)
}
type InterviewUseCase interface {
	Current(context.Context, string) (domain.Interview, error)
	Send(context.Context, domain.Interview, *domain.InterviewSend, []domain.InterviewAction) (domain.InterviewSend, error)
}
