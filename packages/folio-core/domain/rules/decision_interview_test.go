package rules_test

import (
	"testing"
	"time"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

var finishedAt = time.Date(2026, 11, 20, 12, 0, 0, 0, time.UTC)

func treeOrGraph() domain.Question {
	return domain.Question{
		ID: "q1", Round: 1, Title: "Tree or graph", Body: "Tickets block each other across branches.",
		Options: []domain.Option{{Key: "a", Text: "Tree"}, {Key: "b", Text: "Graph"}},
		Rec:     domain.Recommendation{Option: "b", Why: "Edges show blockers."},
		Status:  domain.QuestionAnswered, Durable: true,
		Answer: &domain.Answer{Kind: domain.AnswerAccept, Option: "b"},
		Explore: &domain.Explore{Rows: []domain.ExploreRow{
			{Option: "a", Pros: []string{"simple"}, Cons: []string{"no cross links"}},
			{Option: "b", Pros: []string{"shows blockers"}, Cons: []string{"cycles"}},
		}},
		Thread: []domain.Message{
			{Who: domain.SpeakerUser, Text: "Do we need cycles?"},
			{Who: domain.SpeakerAgent, Text: "No, the server refuses them."},
		},
	}
}

func interviewWith(questions ...domain.Question) (domain.Interview, domain.Issue) {
	ticket := domain.Issue{ID: "t1", ProjectID: "p1", Kind: domain.IssueTicket, Wayfinder: domain.WayfinderGrilling}
	return domain.Interview{ID: "iv1", ProjectID: "p1", IssueID: "t1", State: domain.InterviewState{Questions: questions}}, ticket
}

func TestOnlyAnsweredDurableQuestionsBecomeDecisions(t *testing.T) {
	routine := treeOrGraph()
	routine.ID, routine.Title, routine.Durable = "q2", "Name the column", false
	deferred := treeOrGraph()
	deferred.ID, deferred.Title, deferred.Status, deferred.Answer = "q3", "Where edges leave", domain.QuestionDeferred, nil

	interview, ticket := interviewWith(treeOrGraph(), routine, deferred)
	got, err := rules.DecisionsFromInterview(interview, ticket, "u1", finishedAt, nil)
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != 1 || got[0].QuestionID != "q1" {
		t.Fatalf("decisions = %+v", got)
	}
}

func TestAnAcceptedRecommendationMapsToMADR(t *testing.T) {
	interview, ticket := interviewWith(treeOrGraph())
	got, err := rules.DecisionsFromInterview(interview, ticket, "u1", finishedAt, nil)
	if err != nil {
		t.Fatal(err)
	}
	d := got[0]
	if d.Status != domain.DecisionProposed || d.ProjectID != "p1" || d.IssueID != "t1" || d.InterviewID != "iv1" ||
		d.CreatedBy != "u1" || !d.CreatedAt.Equal(finishedAt) || d.Slug != "tree-or-graph" {
		t.Fatalf("decision = %+v", d)
	}
	c := d.Content
	if c.Title != "Tree or graph" || c.Chosen != "b" || c.Outcome != "Graph" || c.Why != "Edges show blockers." {
		t.Fatalf("content = %+v", c)
	}
	if len(c.Options) != 2 || c.Options[0].Pros[0] != "simple" || c.Options[1].Cons[0] != "cycles" {
		t.Fatalf("options = %+v", c.Options)
	}
	want := "Tickets block each other across branches.\n\nDiscussion:\n\n- user: Do we need cycles?\n- agent: No, the server refuses them."
	if c.Context != want {
		t.Fatalf("context = %q", c.Context)
	}
}

func TestAnotherOptionDropsTheRecommendationsWhy(t *testing.T) {
	q := treeOrGraph()
	q.Answer = &domain.Answer{Kind: domain.AnswerOption, Option: "a"}
	interview, ticket := interviewWith(q)
	got, err := rules.DecisionsFromInterview(interview, ticket, "u1", finishedAt, nil)
	if err != nil {
		t.Fatal(err)
	}
	if c := got[0].Content; c.Chosen != "a" || c.Outcome != "Tree" || c.Why != "" {
		t.Fatalf("content = %+v", c)
	}
}

func TestTheRecommendedOptionPickedByHandKeepsTheWhy(t *testing.T) {
	q := treeOrGraph()
	q.Answer = &domain.Answer{Kind: domain.AnswerOption, Option: "b"}
	interview, ticket := interviewWith(q)
	got, _ := rules.DecisionsFromInterview(interview, ticket, "u1", finishedAt, nil)
	if c := got[0].Content; c.Chosen != "b" || c.Why != "Edges show blockers." {
		t.Fatalf("content = %+v", c)
	}
}

func TestATextAnswerKeepsTheOptionsAndChoosesNone(t *testing.T) {
	q := treeOrGraph()
	q.Answer = &domain.Answer{Kind: domain.AnswerText, Text: "A tree with cross links."}
	q.Body, q.Thread, q.Explore = "", nil, nil
	interview, ticket := interviewWith(q)
	got, err := rules.DecisionsFromInterview(interview, ticket, "u1", finishedAt, nil)
	if err != nil {
		t.Fatal(err)
	}
	c := got[0].Content
	if c.Chosen != "" || c.Outcome != "A tree with cross links." || c.Why != "" || c.Context != "" || len(c.Options) != 2 {
		t.Fatalf("content = %+v", c)
	}
	if c.Options[0].Pros == nil || c.Options[0].Cons == nil {
		t.Fatalf("options without explore must hold empty lists, got %+v", c.Options)
	}
}

func TestDecisionSlugsAvoidTakenOnesAndEachOther(t *testing.T) {
	second := treeOrGraph()
	second.ID = "q2"
	interview, ticket := interviewWith(treeOrGraph(), second)
	got, err := rules.DecisionsFromInterview(interview, ticket, "u1", finishedAt, map[string]bool{"tree-or-graph": true})
	if err != nil {
		t.Fatal(err)
	}
	if got[0].Slug != "tree-or-graph-2" || got[1].Slug != "tree-or-graph-3" {
		t.Fatalf("slugs = %s, %s", got[0].Slug, got[1].Slug)
	}
}

func TestUniqueSlug(t *testing.T) {
	long := "a-very-long-title-that-goes-on-and-on-past-the-fifty-character-mark"
	for _, tc := range []struct {
		base  string
		taken map[string]bool
		want  string
	}{
		{"tree", nil, "tree"},
		{"tree", map[string]bool{"tree": true, "tree-2": true}, "tree-3"},
		{"", nil, "decision"},
		{long, nil, "a-very-long-title-that-goes-on-and-on-past-the-fif"},
	} {
		if got := rules.UniqueSlug(tc.base, "decision", tc.taken); got != tc.want {
			t.Errorf("UniqueSlug(%q) = %q, want %q", tc.base, got, tc.want)
		}
	}
}
