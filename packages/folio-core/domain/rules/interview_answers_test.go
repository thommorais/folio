package rules_test

import (
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

func stateWith(answers map[string]*domain.Answer) domain.InterviewState {
	var s domain.InterviewState
	for _, id := range []string{"q1", "q2"} {
		q := domain.Question{ID: id, Status: domain.QuestionOpen}
		if a := answers[id]; a != nil {
			q.Status, q.Answer = domain.QuestionAnswered, a
		}
		s.Questions = append(s.Questions, q)
	}
	return s
}

func sent(actions ...domain.SendAction) []domain.InterviewEvent {
	events := make([]domain.InterviewEvent, len(actions))
	for i, a := range actions {
		events[i] = domain.InterviewEvent{Seq: i + 1, Actions: []domain.SendAction{a}}
	}
	return events
}

func TestAnAgentRecordsOnlyTheAnswerTheUserSent(t *testing.T) {
	graph := &domain.Answer{Kind: domain.AnswerOption, Option: "b"}
	tree := &domain.Answer{Kind: domain.AnswerOption, Option: "a"}
	events := sent(
		domain.SendAction{Type: domain.SendAnswer, Q: "q1", Kind: domain.AnswerOption, Option: "a"},
		domain.SendAction{Type: domain.SendAnswer, Q: "q1", Kind: domain.AnswerOption, Option: "b"},
	)

	if err := rules.CheckAnswersSent(stateWith(nil), stateWith(map[string]*domain.Answer{"q1": graph}), events); err != nil {
		t.Fatalf("the latest sent answer: %v", err)
	}
	if err := rules.CheckAnswersSent(stateWith(nil), stateWith(map[string]*domain.Answer{"q1": tree}), events); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("an older sent answer: want a conflict, got %v", err)
	}
	if err := rules.CheckAnswersSent(stateWith(nil), stateWith(map[string]*domain.Answer{"q2": graph}), events); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("an answer the user never sent: want a conflict, got %v", err)
	}
}

func TestAnAgentKeepsOrClearsARecordedAnswer(t *testing.T) {
	text := &domain.Answer{Kind: domain.AnswerText, Text: "interview"}
	before := stateWith(map[string]*domain.Answer{"q1": text})

	if err := rules.CheckAnswersSent(before, before, nil); err != nil {
		t.Fatalf("an unchanged answer: %v", err)
	}
	if err := rules.CheckAnswersSent(before, stateWith(nil), nil); err != nil {
		t.Fatalf("a cleared answer: %v", err)
	}
	changed := stateWith(map[string]*domain.Answer{"q1": {Kind: domain.AnswerText, Text: "grilling"}})
	if err := rules.CheckAnswersSent(before, changed, nil); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("a changed answer: want a conflict, got %v", err)
	}
}

func TestASentTextAnswerMatchesWithoutItsOuterSpaces(t *testing.T) {
	events := sent(domain.SendAction{Type: domain.SendAnswer, Q: "q1", Kind: domain.AnswerText, Text: " interview \n"})
	after := stateWith(map[string]*domain.Answer{"q1": {Kind: domain.AnswerText, Text: "interview"}})

	if err := rules.CheckAnswersSent(stateWith(nil), after, events); err != nil {
		t.Fatal(err)
	}
}
