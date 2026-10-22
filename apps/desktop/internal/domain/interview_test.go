package domain

import (
	"testing"
	"time"
)

func TestInterviewStagingKeepsOneDecisionAndOrdersActions(t *testing.T) {
	s := InterviewSession{}
	s.StageDecision("q2", InterviewAction{Type: "answer", Kind: "text", Text: "Answer"})
	s.StageDecision("q2", InterviewAction{Type: "defer"})
	s.StageDecision("q1", InterviewAction{Type: "answer", Kind: "accept"})
	s.ToggleExplore("q1")
	s.AddThread("q1", " why? ")
	actions := s.Actions([]Question{{ID: "q1"}, {ID: "q2"}})
	if len(actions) != 4 || actions[0].Q != "q1" || actions[0].Type != "answer" || actions[1].Type != "explore" || actions[2].Text != "why?" || actions[3].Type != "defer" {
		t.Fatalf("actions=%+v", actions)
	}
	s.ClearDecision("q1")
	if s.Count() != 3 {
		t.Fatal(s.Count())
	}
}

func TestInterviewLocksAndQuestionSelection(t *testing.T) {
	now := time.Now()
	i := Interview{AgentStatus: "working", AgentSince: now}
	if i.CanSend(nil, now) {
		t.Fatal("can send while agent works")
	}
	i.AgentSince = now.Add(-6 * time.Minute)
	if !i.CanSend(nil, now) {
		t.Fatal("stuck agent locks send forever")
	}
	i.AgentStatus = "waiting"
	pending := &InterviewSend{Seq: 2, At: now}
	if i.CanSend(pending, now) {
		t.Fatal("can send unhandled batch")
	}
	i.Handled = 2
	if !i.CanSend(pending, now) {
		t.Fatal("handled batch locks send")
	}
	i.FinishedAt = &now
	if i.CanSend(nil, now) {
		t.Fatal("can send finished interview")
	}
	questions := []Question{{ID: "old", Round: 1, Status: "open"}, {ID: "done", Round: 2, Status: "answered"}, {ID: "new", Round: 2, Status: "reopened"}}
	if got := FirstOpenQuestion(questions); got != "new" {
		t.Fatal(got)
	}
}
