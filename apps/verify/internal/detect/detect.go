package detect

import (
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

type Stack string

const (
	Go         Stack = "go"
	Node       Stack = "node"
	TypeScript Stack = "typescript"
	React      Stack = "react"
	Ruby       Stack = "ruby"
	Rails      Stack = "rails"
)

func Stacks(dir string) []Stack {
	var out []Stack
	if exists(dir, "go.mod") {
		out = append(out, Go)
	}
	if exists(dir, "package.json") {
		out = append(out, Node)
		if exists(dir, "tsconfig.json") {
			out = append(out, TypeScript)
		}
		if dependsOn(dir, "react") {
			out = append(out, React)
		}
	}
	if exists(dir, "Gemfile") {
		out = append(out, Ruby)
		if exists(dir, "bin/rails") {
			out = append(out, Rails)
		}
	}
	return out
}

func ChangedFiles(dir string) ([]string, error) {
	if _, err := git(dir, "rev-parse", "--is-inside-work-tree"); err != nil {
		return nil, fmt.Errorf("%s is not in a git repository", dir)
	}
	tracked, err := git(dir, "diff", "--name-only", "--relative", "HEAD")
	if err != nil {
		tracked, err = git(dir, "ls-files", "--cached")
		if err != nil {
			return nil, err
		}
	}
	untracked, err := git(dir, "ls-files", "--others", "--exclude-standard")
	if err != nil {
		return nil, err
	}
	return append(lines(tracked), lines(untracked)...), nil
}

func RepoKey(dir string) string {
	if url, err := git(dir, "config", "--get", "remote.origin.url"); err == nil && strings.TrimSpace(url) != "" {
		return strings.TrimSpace(url)
	}
	if abs, err := filepath.Abs(dir); err == nil {
		return abs
	}
	return dir
}

func RepoPath(dir string) string {
	prefix, err := git(dir, "rev-parse", "--show-prefix")
	if err != nil {
		return ""
	}
	return strings.TrimSuffix(strings.TrimSpace(prefix), "/")
}

func exists(dir, name string) bool {
	_, err := os.Stat(filepath.Join(dir, name))
	return err == nil
}

func dependsOn(dir, name string) bool {
	raw, err := os.ReadFile(filepath.Join(dir, "package.json"))
	if err != nil {
		return false
	}
	var pkg struct {
		Dependencies    map[string]string `json:"dependencies"`
		DevDependencies map[string]string `json:"devDependencies"`
	}
	if json.Unmarshal(raw, &pkg) != nil {
		return false
	}
	_, dep := pkg.Dependencies[name]
	_, dev := pkg.DevDependencies[name]
	return dep || dev
}

func git(dir string, args ...string) (string, error) {
	cmd := exec.Command("git", args...)
	cmd.Dir = dir
	out, err := cmd.Output()
	return string(out), err
}

func lines(s string) []string {
	var out []string
	for _, line := range strings.Split(s, "\n") {
		if line = strings.TrimSpace(line); line != "" {
			out = append(out, line)
		}
	}
	return out
}
