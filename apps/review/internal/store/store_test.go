package store

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"slices"
	"sync"
	"testing"
	"time"
)

func open(t *testing.T) (*Store, string) {
	t.Helper()
	path := filepath.Join(t.TempDir(), "folio-review", "rv1.ndjson")
	s := Open(path)
	s.now = func() time.Time { return time.Date(2026, 11, 25, 12, 0, 0, 0, time.UTC) }
	return s, path
}

func event(key string, expected int) Event {
	return Event{Key: key, Actor: "agent_a", Action: "finding_submitted", ExpectedRevision: expected, Payload: json.RawMessage(`{"claim":"x"}`)}
}

func TestAppendNumbersEventsFromOne(t *testing.T) {
	s, _ := open(t)

	first, err := s.Append(event("k1", 0))
	if err != nil {
		t.Fatal(err)
	}
	second, err := s.Append(event("k2", 1))
	if err != nil {
		t.Fatal(err)
	}

	if first.Seq != 1 || second.Seq != 2 || !first.At.Equal(s.now()) {
		t.Fatalf("first %+v second %+v", first, second)
	}
	log, err := s.Read()
	if err != nil {
		t.Fatal(err)
	}
	if len(log.Events) != 2 || log.Events[1].Key != "k2" || log.Revision() != 2 || log.Truncated {
		t.Fatalf("log %+v", log)
	}
}

func TestReadOfAMissingFileIsEmpty(t *testing.T) {
	s, _ := open(t)

	log, err := s.Read()

	if err != nil || len(log.Events) != 0 || log.Revision() != 0 {
		t.Fatalf("log %+v err %v", log, err)
	}
}

func TestAppendWithARepeatedKeyReturnsTheOriginalAndAppendsNothing(t *testing.T) {
	s, path := open(t)
	original, err := s.Append(event("k1", 0))
	if err != nil {
		t.Fatal(err)
	}
	before, _ := os.ReadFile(path)

	again, err := s.Append(event("k1", 0))

	after, _ := os.ReadFile(path)
	if err != nil || again.Seq != original.Seq || string(before) != string(after) {
		t.Fatalf("again %+v err %v", again, err)
	}
}

func TestAppendWithAStaleRevisionIsRefusedAndTheFileDoesNotChange(t *testing.T) {
	s, path := open(t)
	for i, key := range []string{"k1", "k2"} {
		if _, err := s.Append(event(key, i)); err != nil {
			t.Fatal(err)
		}
	}
	before, _ := os.ReadFile(path)

	_, err := s.Append(event("k3", 1))

	after, _ := os.ReadFile(path)
	stale, ok := errors.AsType[*StaleError](err)
	if !ok || stale.Expected != 1 || stale.Current != 2 || string(before) != string(after) {
		t.Fatalf("err %v", err)
	}
}

func TestConcurrentAppendsGetConsecutiveSeqsAndLoseNothing(t *testing.T) {
	_, path := open(t)
	const writers = 20
	var wg sync.WaitGroup
	for i := range writers {
		wg.Go(func() {
			s := Open(path)
			for {
				log, err := s.Read()
				if err != nil {
					t.Error(err)
					return
				}
				_, err = s.Append(event(string(rune('a'+i)), log.Revision()))
				if _, ok := errors.AsType[*StaleError](err); ok {
					continue
				}
				if err != nil {
					t.Error(err)
				}
				return
			}
		})
	}
	wg.Wait()

	log, err := Open(path).Read()
	if err != nil {
		t.Fatal(err)
	}
	var seqs []int
	keys := map[string]bool{}
	for _, e := range log.Events {
		seqs = append(seqs, e.Seq)
		keys[e.Key] = true
	}
	want := make([]int, writers)
	for i := range want {
		want[i] = i + 1
	}
	if !slices.Equal(seqs, want) || len(keys) != writers {
		t.Fatalf("seqs %v keys %d", seqs, len(keys))
	}
}

func TestReadIgnoresATruncatedLastLineAndReportsIt(t *testing.T) {
	s, path := open(t)
	if _, err := s.Append(event("k1", 0)); err != nil {
		t.Fatal(err)
	}
	f, err := os.OpenFile(path, os.O_APPEND|os.O_WRONLY, 0)
	if err != nil {
		t.Fatal(err)
	}
	f.WriteString(`{"seq":2,"idempotency_key":"k2","act`)
	f.Close()

	log, err := s.Read()

	if err != nil || len(log.Events) != 1 || !log.Truncated || log.Revision() != 1 {
		t.Fatalf("log %+v err %v", log, err)
	}
}

func TestAppendAfterATruncatedLineDropsTheFragment(t *testing.T) {
	s, path := open(t)
	if _, err := s.Append(event("k1", 0)); err != nil {
		t.Fatal(err)
	}
	f, err := os.OpenFile(path, os.O_APPEND|os.O_WRONLY, 0)
	if err != nil {
		t.Fatal(err)
	}
	f.WriteString(`{"seq":2,"idem`)
	f.Close()

	e, err := s.Append(event("k2", 1))
	if err != nil || e.Seq != 2 {
		t.Fatalf("event %+v err %v", e, err)
	}
	log, err := s.Read()
	if err != nil || len(log.Events) != 2 || log.Truncated {
		t.Fatalf("log %+v err %v", log, err)
	}
}

func TestReadRefusesACorruptLineBeforeTheEnd(t *testing.T) {
	s, path := open(t)
	os.MkdirAll(filepath.Dir(path), 0o755)
	os.WriteFile(path, []byte("not json\n{\"seq\":1}\n"), 0o600)

	_, err := s.Read()

	if err == nil {
		t.Fatal("want an error")
	}
}
