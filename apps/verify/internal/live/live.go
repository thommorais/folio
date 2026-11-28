package live

import (
	"crypto/rand"
	"encoding/hex"
	"net"
	"sync"
	"time"

	events "folio/verify-events"

	"folio/verify/internal/report"
)

const (
	dialTimeout  = 500 * time.Millisecond
	writeTimeout = time.Second
)

type Session struct {
	mu     sync.Mutex
	conn   net.Conn
	enc    *events.Encoder
	runID  string
	dialed bool
	lost   bool
}

func Dial(path string) *Session {
	s := &Session{runID: newID()}
	conn, err := net.DialTimeout("unix", path, dialTimeout)
	if err != nil {
		return s
	}
	s.conn, s.enc, s.dialed = conn, events.NewEncoder(conn), true
	return s
}

func Off() *Session { return &Session{runID: newID()} }

func (s *Session) Connected() bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.dialed && !s.lost
}

func (s *Session) Start(r report.Report, checks []report.Check) {
	s.send(events.Event{Type: events.RunStarted, Repo: r.Repo, Path: r.Path, Goal: r.Goal, Checks: checks})
}

func (s *Session) CheckStarted(c report.Check) {
	c.Status = events.Running
	s.send(events.Event{Type: events.CheckStarted, Check: &c})
}

func (s *Session) CheckFinished(c report.Check) {
	s.send(events.Event{Type: events.CheckFinished, Check: &c})
}

func (s *Session) Judged(j report.Judgment) {
	s.send(events.Event{Type: events.Judged, Judgment: &j})
}

func (s *Session) Finish(failed bool) {
	s.send(events.Event{Type: events.RunFinished, Failed: failed})
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.conn != nil {
		s.conn.Close()
		s.conn = nil
	}
}

func (s *Session) send(e events.Event) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.conn == nil {
		return
	}
	e.RunID, e.At = s.runID, time.Now().UTC()
	_ = s.conn.SetWriteDeadline(time.Now().Add(writeTimeout))
	if err := s.enc.Encode(e); err != nil {
		s.conn.Close()
		s.conn, s.lost = nil, true
	}
}

func newID() string {
	b := make([]byte, 8)
	_, _ = rand.Read(b)
	return hex.EncodeToString(b)
}
