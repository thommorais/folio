package app_test

import (
	"context"
	"testing"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type countingContent struct{ loads map[string]int }

func (c *countingContent) hit(key string) {
	if c.loads == nil {
		c.loads = map[string]int{}
	}
	c.loads[key]++
}

func (c *countingContent) Issues(_ context.Context, project string, _ int, archived bool) ([]domain.Issue, error) {
	if archived {
		c.hit("archived:" + project)
	} else {
		c.hit("issues:" + project)
	}
	return []domain.Issue{{ID: "i1", ProjectID: project}}, nil
}

func (c *countingContent) Entries(_ context.Context, project string, filter domain.EntryFilter) ([]domain.Entry, error) {
	c.hit("entries:" + project + ":" + string(filter.Kind))
	return []domain.Entry{{ID: "e1"}}, nil
}

func (c *countingContent) Plans(_ context.Context, project string, _ int) ([]domain.Plan, error) {
	c.hit("plans:" + project)
	return []domain.Plan{{ID: "pl1"}}, nil
}

func loadAll(content *app.ContentService, projects ...string) {
	ctx := context.Background()
	for _, p := range projects {
		_, _ = content.Issues(ctx, p, false)
		_, _ = content.Issues(ctx, p, true)
		_, _ = content.Plans(ctx, p)
		_, _ = content.Entries(ctx, p, domain.EntryFilter{Kind: domain.EntryLog})
	}
}

func TestContentCachesEachQuery(t *testing.T) {
	repo := &countingContent{}
	content := app.NewContentService(repo)

	loadAll(content, "p1", "p2")
	loadAll(content, "p1", "p2")

	for key, n := range repo.loads {
		if n != 1 {
			t.Fatalf("%s loaded %d times", key, n)
		}
	}
	if len(repo.loads) != 8 {
		t.Fatalf("loads %v", repo.loads)
	}
}

func TestContentReturnsCopies(t *testing.T) {
	content := app.NewContentService(&countingContent{})
	ctx := context.Background()

	first, _ := content.Issues(ctx, "p1", false)
	first[0].Title = "changed by a caller"
	second, _ := content.Issues(ctx, "p1", false)
	if second[0].Title != "" {
		t.Fatal("a caller changed the cached list")
	}
}

func TestContentChangeForgetsOnlyThatTopicAndProject(t *testing.T) {
	repo := &countingContent{}
	content := app.NewContentService(repo)
	loadAll(content, "p1", "p2")

	content.Changed(domain.Change{Topic: domain.TopicIssues, ProjectID: "p1"})
	loadAll(content, "p1", "p2")

	want := map[string]int{
		"issues:p1": 2, "archived:p1": 2, "plans:p1": 1, "entries:p1:log": 1,
		"issues:p2": 1, "archived:p2": 1, "plans:p2": 1, "entries:p2:log": 1,
	}
	for key, n := range want {
		if repo.loads[key] != n {
			t.Fatalf("%s loaded %d times, want %d (all %v)", key, repo.loads[key], n, repo.loads)
		}
	}
}

func TestContentChangeWithoutProjectForgetsTheTopicEverywhere(t *testing.T) {
	repo := &countingContent{}
	content := app.NewContentService(repo)
	loadAll(content, "p1", "p2")

	content.Changed(domain.Change{Topic: domain.TopicEntries})
	content.Changed(domain.Change{Topic: domain.TopicPlans, ProjectID: "p2"})
	loadAll(content, "p1", "p2")

	if repo.loads["entries:p1:log"] != 2 || repo.loads["entries:p2:log"] != 2 {
		t.Fatalf("entries were not forgotten everywhere: %v", repo.loads)
	}
	if repo.loads["plans:p1"] != 1 || repo.loads["plans:p2"] != 2 {
		t.Fatalf("plans: %v", repo.loads)
	}
	if repo.loads["issues:p1"] != 1 {
		t.Fatalf("issues were forgotten: %v", repo.loads)
	}
}

func TestContentForgetAndResyncClearEverything(t *testing.T) {
	for _, clear := range []func(*app.ContentService){
		func(c *app.ContentService) { c.Forget() },
		func(c *app.ContentService) { c.Changed(domain.Change{Topic: domain.TopicAll}) },
	} {
		repo := &countingContent{}
		content := app.NewContentService(repo)
		loadAll(content, "p1")
		clear(content)
		loadAll(content, "p1")
		for key, n := range repo.loads {
			if n != 2 {
				t.Fatalf("%s loaded %d times, want 2", key, n)
			}
		}
	}
}

type countingRecords struct {
	ports.RecordRepository
	loads map[string]int
}

func (r *countingRecords) hit(key string) {
	if r.loads == nil {
		r.loads = map[string]int{}
	}
	r.loads[key]++
}

func (r *countingRecords) Knowledge(_ context.Context, term string, _ int) ([]domain.Knowledge, error) {
	r.hit("knowledge:" + term)
	return []domain.Knowledge{{Slug: "k"}}, nil
}
func (r *countingRecords) Note(_ context.Context, ref string) (domain.Knowledge, error) {
	r.hit("note:" + ref)
	return domain.Knowledge{Slug: ref}, nil
}
func (r *countingRecords) Plan(_ context.Context, id string) (domain.Plan, error) {
	r.hit("plan:" + id)
	return domain.Plan{ID: id}, nil
}
func (r *countingRecords) Entry(_ context.Context, id string) (domain.Entry, error) {
	r.hit("entry:" + id)
	return domain.Entry{ID: id}, nil
}
func (r *countingRecords) EntryBySlug(_ context.Context, project, slug string) (domain.Entry, error) {
	r.hit("slug:" + project + "/" + slug)
	return domain.Entry{Slug: slug}, nil
}
func (r *countingRecords) Search(_ context.Context, term string, _ int) ([]domain.SearchHit, error) {
	r.hit("search:" + term)
	return nil, nil
}

func readRecords(records *app.RecordService) {
	ctx := context.Background()
	_, _ = records.Knowledge(ctx, "")
	_, _ = records.Knowledge(ctx, "go")
	_, _ = records.Note(ctx, "k")
	_, _ = records.Plan(ctx, "pl1")
	_, _ = records.Entry(ctx, "e1")
	_, _ = records.EntryBySlug(ctx, "p1", "doc")
	_, _ = records.Search(ctx, "go")
}

func TestRecordsCacheReadsButNotSearch(t *testing.T) {
	repo := &countingRecords{}
	records := app.NewRecordService(repo)

	readRecords(records)
	readRecords(records)

	for key, n := range repo.loads {
		want := 1
		if key == "search:go" {
			want = 2
		}
		if n != want {
			t.Fatalf("%s loaded %d times, want %d", key, n, want)
		}
	}
}

func TestRecordsForgetByTopic(t *testing.T) {
	cases := []struct {
		topic     domain.Topic
		reloaded  []string
		untouched []string
	}{
		{domain.TopicKnowledge, []string{"knowledge:", "knowledge:go", "note:k"}, []string{"plan:pl1", "entry:e1", "slug:p1/doc"}},
		{domain.TopicPlans, []string{"plan:pl1"}, []string{"knowledge:", "note:k", "entry:e1"}},
		{domain.TopicEntries, []string{"entry:e1", "slug:p1/doc"}, []string{"knowledge:", "plan:pl1"}},
		{domain.TopicAll, []string{"knowledge:", "note:k", "plan:pl1", "entry:e1", "slug:p1/doc"}, nil},
	}
	for _, tc := range cases {
		repo := &countingRecords{}
		records := app.NewRecordService(repo)
		readRecords(records)
		records.Changed(domain.Change{Topic: tc.topic})
		readRecords(records)
		for _, key := range tc.reloaded {
			if repo.loads[key] != 2 {
				t.Fatalf("%s: %s loaded %d times, want 2", tc.topic, key, repo.loads[key])
			}
		}
		for _, key := range tc.untouched {
			if repo.loads[key] != 1 {
				t.Fatalf("%s: %s loaded %d times, want 1", tc.topic, key, repo.loads[key])
			}
		}
	}
}

type recordingListener struct{ changes []domain.Change }

func (l *recordingListener) Changed(c domain.Change) { l.changes = append(l.changes, c) }

func TestTicketWritesNotifyListeners(t *testing.T) {
	issue := domain.Issue{ID: "i1", ProjectID: "p1", Status: domain.StatusPending, Wayfinder: "decision"}
	cases := []struct {
		name  string
		write func(*app.TicketService) error
		want  []domain.Change
	}{
		{"create", func(s *app.TicketService) error {
			_, err := s.CreateTicket(context.Background(), "p1", domain.IssueEdit{Title: "New", Priority: domain.PriorityMedium})
			return err
		}, []domain.Change{{Topic: domain.TopicIssues, ProjectID: "p1"}}},
		{"status", func(s *app.TicketService) error {
			return s.SetStatus(context.Background(), issue, domain.StatusInProgress, 0)
		}, []domain.Change{{Topic: domain.TopicIssues, ProjectID: "p1"}}},
		{"resolve", func(s *app.TicketService) error {
			return s.Resolve(context.Background(), issue, "Answer", "Detail", domain.StatusDone)
		}, []domain.Change{{Topic: domain.TopicIssues, ProjectID: "p1"}, {Topic: domain.TopicEntries, ProjectID: "p1"}}},
		{"edit", func(s *app.TicketService) error {
			return s.EditIssue(context.Background(), "i1", domain.IssueEdit{Title: "Renamed", Priority: domain.PriorityMedium})
		}, []domain.Change{{Topic: domain.TopicIssues}}},
		{"archive", func(s *app.TicketService) error { return s.ArchiveIssue(context.Background(), "i1", true) },
			[]domain.Change{{Topic: domain.TopicIssues}}},
		{"delete", func(s *app.TicketService) error { return s.DeleteIssue(context.Background(), "i1") },
			[]domain.Change{{Topic: domain.TopicIssues}}},
	}
	for _, tc := range cases {
		listener := &recordingListener{}
		s := app.NewTicketService(&writeRepo{}, listener)
		if err := tc.write(s); err != nil {
			t.Fatalf("%s: %v", tc.name, err)
		}
		if len(listener.changes) != len(tc.want) {
			t.Fatalf("%s: changes %v, want %v", tc.name, listener.changes, tc.want)
		}
		for i := range tc.want {
			if listener.changes[i] != tc.want[i] {
				t.Fatalf("%s: changes %v, want %v", tc.name, listener.changes, tc.want)
			}
		}
	}
}

type writeRepo struct{ ports.TicketRepository }

func (writeRepo) CreateTicket(context.Context, string, domain.IssueEdit) (string, error) {
	return "i2", nil
}
func (writeRepo) PatchIssue(context.Context, string, domain.IssuePatch) error { return nil }
func (writeRepo) EditIssue(context.Context, string, domain.IssueEdit) error   { return nil }
func (writeRepo) DeleteIssue(context.Context, string) error                   { return nil }
func (writeRepo) CreateResolution(context.Context, string, string, string) (string, error) {
	return "e2", nil
}

func TestInterviewSendNotifiesListeners(t *testing.T) {
	listener := &recordingListener{}
	s := app.NewInterviewService(&interviewRepo{}, listener)
	i := domain.Interview{IssueID: "i", AgentStatus: "waiting", State: domain.InterviewState{Questions: []domain.Question{{ID: "q", Status: "open", Options: []domain.InterviewOption{{Key: "A"}}, Rec: domain.Recommendation{Option: "A"}}}}}

	if _, err := s.Send(context.Background(), i, nil, []domain.InterviewAction{{Type: "answer", Q: "q", Kind: "option", Option: "A"}}); err != nil {
		t.Fatalf("Send: %v", err)
	}
	want := []domain.Change{{Topic: domain.TopicIssues}, {Topic: domain.TopicEntries}}
	if len(listener.changes) != 2 || listener.changes[0] != want[0] || listener.changes[1] != want[1] {
		t.Fatalf("changes %v, want %v", listener.changes, want)
	}
}
