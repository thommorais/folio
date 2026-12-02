package socket

import (
	"context"
	"errors"
	"fmt"
	"net"
	"os"
	"path/filepath"
	"time"

	events "folio/verify-events"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type Feed struct {
	path   string
	review func(domain.Review)
}

var _ ports.RunFeed = (*Feed)(nil)

func New(path string) *Feed { return &Feed{path: path, review: func(domain.Review) {}} }

func (f *Feed) WithReviews(review func(domain.Review)) *Feed {
	f.review = review
	return f
}

func (f *Feed) Listen(ctx context.Context, apply func(domain.RunUpdate)) error {
	if err := os.MkdirAll(filepath.Dir(f.path), 0o700); err != nil {
		return err
	}
	if conn, err := net.DialTimeout("unix", f.path, 200*time.Millisecond); err == nil {
		conn.Close()
		return fmt.Errorf("another folio desktop is listening at %s", f.path)
	}
	if err := os.Remove(f.path); err != nil && !errors.Is(err, os.ErrNotExist) {
		return err
	}
	ln, err := net.Listen("unix", f.path)
	if err != nil {
		return err
	}
	defer os.Remove(f.path)
	if err := os.Chmod(f.path, 0o600); err != nil {
		ln.Close()
		return err
	}
	go func() {
		<-ctx.Done()
		ln.Close()
	}()
	for {
		conn, err := ln.Accept()
		if err != nil {
			if ctx.Err() != nil {
				return nil
			}
			return err
		}
		go serve(ctx, conn, apply, f.review)
	}
}

func serve(ctx context.Context, conn net.Conn, apply func(domain.RunUpdate), review func(domain.Review)) {
	done := make(chan struct{})
	defer close(done)
	go func() {
		select {
		case <-ctx.Done():
		case <-done:
		}
		conn.Close()
	}()

	open := map[string]bool{}
	dec := events.NewDecoder(conn)
	for {
		e, err := dec.Decode()
		if err != nil {
			for id := range open {
				apply(domain.RunUpdate{Kind: domain.RunLost, RunID: id, At: time.Now().UTC()})
			}
			return
		}
		if e.Type == events.ReviewChanged {
			if e.Review != nil {
				review(domain.Review{ID: e.Review.ID, Repo: e.Review.Repo, Dir: e.Review.Dir, Goal: e.Review.Goal, Status: e.Review.Status, At: e.At})
			}
			continue
		}
		switch e.Type {
		case events.RunStarted:
			open[e.RunID] = true
		case events.RunFinished:
			delete(open, e.RunID)
		}
		apply(update(e))
	}
}

func update(e events.Event) domain.RunUpdate {
	u := domain.RunUpdate{Kind: domain.RunUpdateKind(e.Type), RunID: e.RunID, At: e.At, Repo: e.Repo, Path: e.Path, Goal: e.Goal, Failed: e.Failed}
	for _, c := range e.Checks {
		u.Checks = append(u.Checks, check(c))
	}
	if e.Check != nil {
		c := check(*e.Check)
		u.Check = &c
	}
	if e.Judgment != nil {
		u.Judgment = &domain.RunJudgment{Kind: e.Judgment.Kind, Check: e.Judgment.Check, Package: e.Judgment.Package, Verdict: e.Judgment.Verdict, Lines: e.Judgment.Lines, Evidence: e.Judgment.Evidence}
	}
	return u
}

func check(c events.Check) domain.VerifyCheck {
	return domain.VerifyCheck{
		Name: c.Name, Package: c.Package, State: domain.CheckState(c.Status), Command: c.Command, Source: c.Source, ExitCode: c.ExitCode,
		Duration: time.Duration(c.DurationMS) * time.Millisecond, Output: c.Output, Scope: c.Scope, Reason: c.Reason,
	}
}
