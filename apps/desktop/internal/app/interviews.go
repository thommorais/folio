package app

import (
	"context"
	"fmt"
	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
	"slices"
	"strings"
	"time"
)

type InterviewService struct {
	repo      ports.InterviewRepository
	listeners listeners
}

var _ ports.InterviewUseCase = (*InterviewService)(nil)

func NewInterviewService(repo ports.InterviewRepository, listeners ...ChangeListener) *InterviewService {
	return &InterviewService{repo: repo, listeners: listeners}
}
func (s *InterviewService) Current(ctx context.Context, id string) (domain.Interview, error) {
	return s.repo.CurrentInterview(ctx, id)
}
func (s *InterviewService) Send(ctx context.Context, i domain.Interview, pending *domain.InterviewSend, actions []domain.InterviewAction) (domain.InterviewSend, error) {
	invalid := func(message string) (domain.InterviewSend, error) {
		return domain.InterviewSend{}, fmt.Errorf("%w: %s", domain.ErrInvalidInput, message)
	}
	if !i.CanSend(pending, time.Now()) {
		return invalid("wait for the agent before sending")
	}
	if len(actions) == 0 {
		return invalid("nothing is staged")
	}
	questions := map[string]domain.Question{}
	for _, q := range i.State.Questions {
		questions[q.ID] = q
	}
	for _, a := range actions {
		if a.Type == "finish" {
			if i.OpenQuestions() > 0 || len(questions) == 0 {
				return invalid("answer or defer every open question first")
			}
			continue
		}
		q, ok := questions[a.Q]
		if !ok {
			return invalid("question is no longer available")
		}
		switch a.Type {
		case "answer":
			switch a.Kind {
			case "text":
				if strings.TrimSpace(a.Text) == "" {
					return invalid("answer is empty")
				}
			case "accept":
				if q.Rec.Option == "" && q.Rec.Text == "" {
					return invalid("no recommendation to accept")
				}
			case "option":
				if !slices.ContainsFunc(q.Options, func(o domain.InterviewOption) bool { return o.Key == a.Option }) {
					return invalid("option is no longer available")
				}
			default:
				return invalid("invalid answer kind")
			}
		case "thread":
			if strings.TrimSpace(a.Text) == "" {
				return invalid("message is empty")
			}
		case "explore", "defer", "reopen":
		default:
			return invalid("invalid action")
		}
	}
	defer s.listeners.notify(domain.Change{Topic: domain.TopicIssues}, domain.Change{Topic: domain.TopicEntries})
	return s.repo.SendInterview(ctx, i.IssueID, actions)
}
