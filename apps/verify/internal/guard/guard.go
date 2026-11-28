package guard

import (
	"path"
	"regexp"
	"slices"
	"strings"
)

var tools = []string{"vitest", "jest", "tsc", "tsgo", "vue-tsc", "eslint", "oxlint", "golangci-lint", "staticcheck", "gosec", "govulncheck", "semgrep"}

var scripts = []string{"test", "lint", "typecheck", "type-check", "types", "check-types", "tsc", "vet", "check"}

var wrappers = []string{"time", "nohup", "exec", "command"}

var managers = []string{"pnpm", "npm", "yarn", "bun"}

var runners = []string{"npx", "bunx", "pnpx"}

var valued = map[string][]string{
	"pnpm": {"-F", "--filter", "-C", "--dir", "--workspace-dir"},
	"npm":  {"-w", "--workspace", "-C", "--prefix"},
	"yarn": {"--cwd"},
	"bun":  {"--cwd", "-F", "--filter"},
	"make": {"-C", "-f", "--file", "--directory", "-j", "-l", "-o", "-W"},
	"just": {"-f", "--justfile", "-d", "--working-directory"},
	"go":   {"-C"},
	"node": {"-r", "--require", "--import", "--loader", "--test-reporter", "--test-reporter-destination", "--test-name-pattern", "--test-skip-pattern"},
}

var testFile = regexp.MustCompile(`(\.(test|spec)\.[cm]?[jt]sx?|_test\.go)$`)

func Check(command string) (string, bool) {
	dir := ""
	for _, words := range segments(command) {
		if len(words) == 2 && words[0] == "cd" {
			dir = path.Join(dir, words[1])
			if path.IsAbs(words[1]) {
				dir = words[1]
			}
			continue
		}
		if refused(words) {
			for _, w := range words {
				if testFile.MatchString(w) {
					if !path.IsAbs(w) && dir != "" {
						w = path.Join(dir, w)
					}
					return "Do not run checks yourself. Run: folio-verify --test " + w, true
				}
			}
			return `Do not run checks yourself. Run: folio-verify --goal "<what you changed>". For one test file, run: folio-verify --test <file>`, true
		}
	}
	return "", false
}

func refused(words []string) bool {
	words = unwrap(words)
	if len(words) == 0 {
		return false
	}
	head, rest := path.Base(words[0]), words[1:]
	switch {
	case slices.Contains(tools, head):
		return true
	case head == "biome":
		return len(rest) > 0 && slices.Contains([]string{"lint", "check", "ci"}, rest[0])
	case head == "playwright":
		return len(rest) > 0 && rest[0] == "test"
	case head == "node":
		return nodeTest(rest)
	case head == "nx":
		return nxCheck(skipFlags("", rest))
	case head == "sh" || head == "bash" || head == "zsh":
		if len(rest) >= 2 && rest[0] == "-c" {
			_, blocked := Check(rest[1])
			return blocked
		}
	case slices.Contains(runners, head):
		return refused(skipFlags("", rest))
	case slices.Contains(managers, head):
		return manager(head, skipFlags(head, rest))
	case head == "go":
		rest = skipFlags(head, rest)
		return len(rest) > 0 && (rest[0] == "test" || rest[0] == "vet")
	case head == "make" || head == "just":
		for _, w := range skipFlags(head, rest) {
			if !strings.HasPrefix(w, "-") && !strings.Contains(w, "=") && isScript(w) {
				return true
			}
		}
	}
	return false
}

func manager(head string, rest []string) bool {
	if len(rest) == 0 {
		return false
	}
	switch sub := rest[0]; sub {
	case "nx":
		return nxCheck(skipFlags("", rest[1:]))
	case "exec", "dlx", "x":
		return refused(skipFlags("", rest[1:]))
	case "run", "run-script":
		script := skipFlags(head, rest[1:])
		return len(script) > 0 && isScript(script[0])
	case "t", "tst":
		return head == "npm"
	default:
		return isScript(sub)
	}
}

func nodeTest(words []string) bool {
	for len(words) > 0 {
		word := words[0]
		if word == "--test" || strings.HasPrefix(word, "--test=") {
			return true
		}
		if !strings.HasPrefix(word, "-") || slices.Contains([]string{"--", "-", "-e", "--eval", "-p", "--print"}, word) {
			return false
		}
		if slices.Contains(valued["node"], word) && len(words) > 1 {
			words = words[2:]
		} else {
			words = words[1:]
		}
	}
	return false
}

func nxCheck(words []string) bool {
	if len(words) == 0 {
		return false
	}
	switch words[0] {
	case "run":
		args := skipFlags("", words[1:])
		if len(args) > 0 {
			parts := strings.Split(args[0], ":")
			return len(parts) > 1 && isScript(parts[1])
		}
	case "run-many", "affected":
		targets := false
		for _, word := range words[1:] {
			if word == "--" {
				break
			}
			if strings.HasPrefix(word, "-") {
				flag, value, assigned := strings.Cut(word, "=")
				targets = slices.Contains([]string{"-t", "--target", "--targets"}, flag)
				if !targets || !assigned {
					continue
				}
				word = value
			}
			if targets {
				for _, target := range strings.Split(word, ",") {
					if isScript(target) {
						return true
					}
				}
			}
		}
	default:
		return isScript(words[0])
	}
	return false
}

func isScript(name string) bool {
	return slices.Contains(scripts, name) || strings.HasPrefix(name, "test:") || strings.HasPrefix(name, "lint:")
}

func unwrap(words []string) []string {
	for len(words) > 0 {
		w := words[0]
		switch {
		case assignment(w):
			words = words[1:]
		case slices.Contains(wrappers, w):
			words = words[1:]
		case w == "env":
			words = words[1:]
			for len(words) > 0 && (assignment(words[0]) || strings.HasPrefix(words[0], "-")) {
				words = words[1:]
			}
		default:
			return words
		}
	}
	return words
}

var name = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]*=`)

func assignment(w string) bool {
	return name.MatchString(w)
}

func skipFlags(head string, words []string) []string {
	for len(words) > 0 && strings.HasPrefix(words[0], "-") {
		if words[0] == "--" {
			return words[1:]
		}
		if slices.Contains(valued[head], words[0]) && len(words) > 1 {
			words = words[2:]
			continue
		}
		words = words[1:]
	}
	return words
}

func segments(command string) [][]string {
	var (
		out      [][]string
		words    []string
		word     strings.Builder
		inWord   bool
		heredocs []heredoc
	)
	endWord := func() {
		if inWord {
			words = append(words, word.String())
			word.Reset()
			inWord = false
		}
	}
	endSegment := func() {
		endWord()
		if len(words) > 0 {
			out = append(out, words)
			words = nil
		}
	}
	runes := []rune(command)
	for i := 0; i < len(runes); i++ {
		r := runes[i]
		switch {
		case r == '\n':
			endSegment()
			for _, h := range heredocs {
				i = skipHeredoc(runes, i+1, h) - 1
			}
			heredocs = nil
		case r == ' ' || r == '\t':
			endWord()
		case strings.ContainsRune(";&|()`", r):
			endSegment()
		case r == '#' && !inWord:
			for i+1 < len(runes) && runes[i+1] != '\n' {
				i++
			}
		case r == '\\' && i+1 < len(runes):
			i++
			if runes[i] != '\n' {
				word.WriteRune(runes[i])
				inWord = true
			}
		case r == '\'':
			inWord = true
			for i++; i < len(runes) && runes[i] != '\''; i++ {
				word.WriteRune(runes[i])
			}
		case r == '"':
			inWord = true
			for i++; i < len(runes) && runes[i] != '"'; i++ {
				if runes[i] == '\\' && i+1 < len(runes) {
					i++
				}
				word.WriteRune(runes[i])
			}
		case r == '<' && i+2 < len(runes) && runes[i+1] == '<' && runes[i+2] == '<':
			endWord()
			i += 2
		case r == '<' && i+1 < len(runes) && runes[i+1] == '<':
			endWord()
			i++
			h := heredoc{}
			if i+1 < len(runes) && runes[i+1] == '-' {
				h.tabs = true
				i++
			}
			for i+1 < len(runes) && (runes[i+1] == ' ' || runes[i+1] == '\t') {
				i++
			}
			var delim strings.Builder
			for i+1 < len(runes) && !strings.ContainsRune(" \t\n;&|()<>", runes[i+1]) {
				i++
				if runes[i] != '\'' && runes[i] != '"' && runes[i] != '\\' {
					delim.WriteRune(runes[i])
				}
			}
			h.delim = delim.String()
			heredocs = append(heredocs, h)
		case r == '$' && i+1 < len(runes) && runes[i+1] == '(':
			endSegment()
		default:
			word.WriteRune(r)
			inWord = true
		}
	}
	endSegment()
	return out
}

type heredoc struct {
	delim string
	tabs  bool
}

func skipHeredoc(runes []rune, start int, h heredoc) int {
	for i := start; i <= len(runes); {
		end := i
		for end < len(runes) && runes[end] != '\n' {
			end++
		}
		line := string(runes[i:end])
		if h.tabs {
			line = strings.TrimLeft(line, "\t")
		}
		if line == h.delim {
			return end
		}
		i = end + 1
	}
	return len(runes)
}
