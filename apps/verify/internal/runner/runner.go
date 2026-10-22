package runner

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"os/exec"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	MaxLines = 80
	MaxBytes = 8 << 10
)

type Command struct {
	Argv    []string
	Dir     string
	Timeout time.Duration
}

type Result struct {
	Command  string
	ExitCode int
	Duration time.Duration
	Output   string
	TimedOut bool
}

func Run(ctx context.Context, c Command) Result {
	if c.Timeout > 0 {
		var cancel context.CancelFunc
		ctx, cancel = context.WithTimeout(ctx, c.Timeout)
		defer cancel()
	}
	var out bytes.Buffer
	cmd := exec.CommandContext(ctx, c.Argv[0], c.Argv[1:]...)
	cmd.Dir = c.Dir
	cmd.Stdout, cmd.Stderr = &out, &out
	cmd.WaitDelay = 2 * time.Second
	isolate(cmd)

	result := Result{Command: Display(c.Argv)}
	start := time.Now()
	err := cmd.Run()
	result.Duration = time.Since(start)

	var exit *exec.ExitError
	switch {
	case ctx.Err() == context.DeadlineExceeded:
		result.TimedOut, result.ExitCode = true, 124
		fmt.Fprintf(&out, "\ntimed out after %v", c.Timeout)
	case errors.Is(err, exec.ErrNotFound):
		result.ExitCode = 127
		fmt.Fprintf(&out, "command not found: %s", c.Argv[0])
	case errors.As(err, &exit):
		result.ExitCode = exit.ExitCode()
	case err != nil:
		result.ExitCode = 126
		out.WriteString(err.Error())
	}
	result.Output = trim(out.String(), MaxLines, MaxBytes)
	return result
}

func Display(argv []string) string {
	parts := make([]string, len(argv))
	for i, arg := range argv {
		if arg == "" || strings.ContainsAny(arg, " \t\n\"'$&|;<>()*?`\\") {
			arg = strconv.Quote(arg)
		}
		parts[i] = arg
	}
	return strings.Join(parts, " ")
}

func trim(s string, maxLines, maxBytes int) string {
	s = strings.TrimRight(s, "\n")
	lines := strings.Split(s, "\n")
	if len(lines) > maxLines {
		omitted := len(lines) - maxLines
		s = fmt.Sprintf("… %d lines omitted\n", omitted) + strings.Join(lines[omitted:], "\n")
	}
	if len(s) > maxBytes {
		cut := len(s) - maxBytes
		for cut < len(s) && !utf8.RuneStart(s[cut]) {
			cut++
		}
		s = fmt.Sprintf("… output cut to the last %d bytes\n", maxBytes) + s[cut:]
	}
	return s
}
