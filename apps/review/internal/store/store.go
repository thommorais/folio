package store

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"time"
)

type Event struct {
	Seq              int             `json:"seq"`
	Key              string          `json:"idempotency_key"`
	Actor            string          `json:"actor"`
	Action           string          `json:"action"`
	ExpectedRevision int             `json:"expected_revision"`
	Payload          json.RawMessage `json:"payload,omitempty"`
	At               time.Time       `json:"at"`
}

type Log struct {
	Events    []Event
	Truncated bool
}

func (l Log) Revision() int {
	if len(l.Events) == 0 {
		return 0
	}
	return l.Events[len(l.Events)-1].Seq
}

func (l Log) Find(key string) (Event, bool) {
	for _, e := range l.Events {
		if e.Key == key {
			return e, true
		}
	}
	return Event{}, false
}

type StaleError struct {
	Expected int
	Current  int
}

func (e *StaleError) Error() string {
	return fmt.Sprintf("the review is at revision %d, not %d. Read it again and resubmit", e.Current, e.Expected)
}

type Store struct {
	path string
	now  func() time.Time
}

func Open(path string) *Store { return &Store{path: path, now: time.Now} }

func (s *Store) Read() (Log, error) {
	f, err := os.Open(s.path)
	if errors.Is(err, fs.ErrNotExist) {
		return Log{}, nil
	}
	if err != nil {
		return Log{}, err
	}
	defer f.Close()
	if err := lock(f, false); err != nil {
		return Log{}, err
	}
	defer unlock(f)
	data, err := io.ReadAll(f)
	if err != nil {
		return Log{}, err
	}
	log, _, err := parse(data)
	return log, err
}

func (s *Store) Append(e Event) (Event, error) {
	if err := os.MkdirAll(filepath.Dir(s.path), 0o700); err != nil {
		return Event{}, err
	}
	f, err := os.OpenFile(s.path, os.O_RDWR|os.O_CREATE, 0o600)
	if err != nil {
		return Event{}, err
	}
	defer f.Close()
	if err := lock(f, true); err != nil {
		return Event{}, err
	}
	defer unlock(f)
	data, err := io.ReadAll(f)
	if err != nil {
		return Event{}, err
	}
	log, complete, err := parse(data)
	if err != nil {
		return Event{}, err
	}
	if original, ok := log.Find(e.Key); ok {
		return original, nil
	}
	if e.ExpectedRevision != log.Revision() {
		return Event{}, &StaleError{Expected: e.ExpectedRevision, Current: log.Revision()}
	}
	if log.Truncated {
		if err := f.Truncate(int64(complete)); err != nil {
			return Event{}, err
		}
	}
	e.Seq, e.At = log.Revision()+1, s.now().UTC()
	line, err := json.Marshal(e)
	if err != nil {
		return Event{}, err
	}
	if _, err := f.WriteAt(append(line, '\n'), int64(complete)); err != nil {
		return Event{}, err
	}
	return e, f.Sync()
}

func parse(data []byte) (Log, int, error) {
	var log Log
	complete := 0
	for len(data[complete:]) > 0 {
		end := bytes.IndexByte(data[complete:], '\n')
		if end < 0 {
			log.Truncated = true
			break
		}
		line := data[complete : complete+end]
		var e Event
		if err := json.Unmarshal(line, &e); err != nil {
			return Log{}, 0, fmt.Errorf("event %d of the review file is not valid: %w", len(log.Events)+1, err)
		}
		log.Events = append(log.Events, e)
		complete += end + 1
	}
	return log, complete, nil
}
