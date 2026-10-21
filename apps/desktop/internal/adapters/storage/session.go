package storage

import (
	"encoding/json"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"sync"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type SessionFile struct {
	path   string
	mu     sync.Mutex
	cached *domain.Session
}

var _ ports.SessionStore = (*SessionFile)(nil)

type sessionRecord struct {
	URL   string `json:"url"`
	Token string `json:"token"`
	Email string `json:"email"`
	Name  string `json:"name"`
}

func NewSessionFile(path string) *SessionFile {
	return &SessionFile{path: path}
}

func (s *SessionFile) Load() (domain.Session, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.load()
}

func (s *SessionFile) load() (domain.Session, error) {
	if s.cached != nil {
		return *s.cached, nil
	}

	data, err := os.ReadFile(s.path)
	if err != nil {
		return domain.Session{}, err
	}
	var record sessionRecord
	if err := json.Unmarshal(data, &record); err != nil {
		return domain.Session{}, err
	}

	session := domain.Session{URL: record.URL, Token: record.Token, Email: record.Email, Name: record.Name}
	s.cached = &session
	return session, nil
}

func (s *SessionFile) Save(session domain.Session) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	if err := os.MkdirAll(filepath.Dir(s.path), 0o700); err != nil {
		return err
	}
	data, err := json.MarshalIndent(sessionRecord{
		URL:   session.URL,
		Token: session.Token,
		Email: session.Email,
		Name:  session.Name,
	}, "", "  ")
	if err != nil {
		return err
	}
	if err := os.WriteFile(s.path, data, 0o600); err != nil {
		return err
	}

	s.cached = &session
	return nil
}

func (s *SessionFile) Clear() error {
	s.mu.Lock()
	defer s.mu.Unlock()

	s.cached = nil
	if err := os.Remove(s.path); err != nil && !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	return nil
}

func (s *SessionFile) Token() string {
	s.mu.Lock()
	defer s.mu.Unlock()

	session, err := s.load()
	if err != nil {
		return ""
	}
	return session.Token
}
