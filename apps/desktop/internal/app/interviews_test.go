package app_test

import (
	"context"
	"errors"
	"testing"
	"time"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type interviewRepo struct {
	ports.InterviewRepository
	calls int
}

func (r *interviewRepo) SendInterview(context.Context, string, []domain.InterviewAction) (domain.InterviewSend, error) {
	r.calls++
	return domain.InterviewSend{Seq: r.calls}, nil
}
func TestInterviewServiceProtectsSendAndFinish(t *testing.T) {
	r := &interviewRepo{}
	s := app.NewInterviewService(r)
	ctx := context.Background()
	i := domain.Interview{IssueID: "i", AgentStatus: "waiting", State: domain.InterviewState{Questions: []domain.Question{{ID: "q", Status: "open", Options: []domain.InterviewOption{{Key: "A"}}, Rec: domain.Recommendation{Option: "A"}}}}}
	for _, actions := range [][]domain.InterviewAction{{}, {{Type: "finish"}}, {{Type: "answer", Q: "q", Kind: "option", Option: "unknown"}}, {{Type: "answer", Q: "q", Kind: "text", Text: " "}}, {{Type: "thread", Q: "missing", Text: "Hi"}}} {
		if _, err := s.Send(ctx, i, nil, actions); !errors.Is(err, domain.ErrInvalidInput) {
			t.Fatalf("accepted %+v: %v", actions, err)
		}
	}
	if r.calls != 0 {
		t.Fatal(r.calls)
	}
	answer := []domain.InterviewAction{{Type: "answer", Q: "q", Kind: "accept"}}
	if _, err := s.Send(ctx, i, nil, answer); err != nil {
		t.Fatal(err)
	}
	if _, err := s.Send(ctx, i, &domain.InterviewSend{Seq: 1, At: time.Now()}, answer); !errors.Is(err, domain.ErrInvalidInput) {
		t.Fatal("sent while pending")
	}
	i.State.Questions[0].Status = "answered"
	if _, err := s.Send(ctx, i, nil, []domain.InterviewAction{{Type: "finish"}}); err != nil {
		t.Fatal(err)
	}
}
