package main

import (
	"context"
	"net"
	"os/exec"
	"strings"
	"time"

	events "folio/verify-events"
)

var notify = func(e events.Event) {
	path, err := events.SocketPath()
	if err != nil {
		return
	}
	conn, err := net.DialTimeout("unix", path, 200*time.Millisecond)
	if err != nil {
		return
	}
	defer conn.Close()
	_ = conn.SetWriteDeadline(time.Now().Add(time.Second))
	_ = events.NewEncoder(conn).Encode(e)
}

func gitLine(ctx context.Context, dir string, args ...string) string {
	cmd := exec.CommandContext(ctx, "git", args...)
	cmd.Dir = dir
	out, err := cmd.Output()
	if err != nil {
		return ""
	}
	return strings.TrimSpace(string(out))
}

func announce(ctx context.Context, repo, id string) {
	_, _, r, err := load(ctx, repo, id)
	if err != nil {
		return
	}
	top := gitLine(ctx, repo, "rev-parse", "--show-toplevel")
	key := gitLine(ctx, repo, "config", "--get", "remote.origin.url")
	if key == "" {
		key = top
	}
	status, _ := r.Status(r.Snapshot)
	notify(events.Event{Type: events.ReviewChanged, At: time.Now().UTC(), Review: &events.Review{
		ID: id, Repo: key, Dir: top, Goal: r.Start.Goal, Status: string(status),
	}})
}
