package comments

import (
	"fmt"
	"strconv"
	"strings"

	"folio/review/internal/review"
)

type NewFile struct {
	Path    string
	Content string
}

const instructions = `# Write a comment under a line, starting with "> ". More "> " lines continue it.
# Lines that start with "#" are ignored. Leave the diff lines as they are.
# Save and close to send every comment at once. Save with no comment to send nothing.
`

const binaryNote = "# binary, no line comments"

type file struct {
	path   string
	binary bool
	lines  []string
}

func Render(diff string, untracked []NewFile) string {
	var b strings.Builder
	b.WriteString(instructions)
	for _, f := range parseDiff(diff) {
		if !f.binary && len(f.lines) == 0 {
			continue
		}
		b.WriteString("\n## " + f.path + "\n")
		if f.binary {
			b.WriteString(binaryNote + "\n")
			continue
		}
		for _, line := range f.lines {
			b.WriteString(line + "\n")
		}
	}
	for _, f := range untracked {
		b.WriteString("\n## " + f.Path + "\n")
		if strings.ContainsRune(f.Content, 0) {
			b.WriteString(binaryNote + "\n")
			continue
		}
		lines := strings.Split(strings.TrimSuffix(f.Content, "\n"), "\n")
		fmt.Fprintf(&b, "@@ -0,0 +1,%d @@\n", len(lines))
		for _, line := range lines {
			b.WriteString("+" + line + "\n")
		}
	}
	return b.String()
}

func parseDiff(diff string) []*file {
	var files []*file
	var current *file
	inHunk, inBinary := false, false
	for _, line := range strings.Split(diff, "\n") {
		switch {
		case strings.HasPrefix(line, "diff --git "):
			current = &file{path: gitPath(line)}
			files = append(files, current)
			inHunk, inBinary = false, false
		case current == nil || inBinary:
		case strings.HasPrefix(line, "GIT binary patch") || strings.HasPrefix(line, "Binary files "):
			current.binary, inBinary = true, true
		case strings.HasPrefix(line, "@@"):
			current.lines = append(current.lines, line)
			inHunk = true
		case inHunk && line != "" && strings.ContainsRune(" +-", rune(line[0])):
			current.lines = append(current.lines, line)
		case !inHunk && strings.HasPrefix(line, "+++ b/"):
			current.path = strings.TrimPrefix(line, "+++ b/")
		case !inHunk && strings.HasPrefix(line, "--- a/") && current.path == "":
			current.path = strings.TrimPrefix(line, "--- a/")
		}
	}
	return files
}

func gitPath(header string) string {
	_, after, ok := strings.Cut(header, " b/")
	if !ok {
		return ""
	}
	return after
}

type target struct {
	file string
	line int
	side string
	code string
}

func Parse(buffer string) ([]review.Comment, error) {
	var out []review.Comment
	var path string
	var last *target
	oldLine, newLine, inHunk, continuing := 0, 0, false, false

	for i, line := range strings.Split(buffer, "\n") {
		if strings.HasPrefix(line, ">") {
			if last == nil {
				return nil, fmt.Errorf("line %d: a comment must sit under a diff line", i+1)
			}
			text := strings.TrimPrefix(strings.TrimPrefix(line, ">"), " ")
			if continuing {
				out[len(out)-1].Text += "\n" + text
			} else {
				out = append(out, review.Comment{File: last.file, Line: last.line, Side: last.side, Code: last.code, Text: text})
				continuing = true
			}
			continue
		}
		continuing = false
		switch {
		case strings.HasPrefix(line, "## "):
			path, inHunk, last = strings.TrimPrefix(line, "## "), false, nil
		case strings.HasPrefix(line, "#"):
		case strings.HasPrefix(line, "@@"):
			oldLine, newLine = hunkStart(line)
			inHunk = true
		case !inHunk:
		case strings.HasPrefix(line, "+"):
			last = &target{path, newLine, "new", line[1:]}
			newLine++
		case strings.HasPrefix(line, "-"):
			last = &target{path, oldLine, "old", line[1:]}
			oldLine++
		case line == "" || strings.HasPrefix(line, " "):
			last = &target{path, newLine, "new", strings.TrimPrefix(line, " ")}
			oldLine++
			newLine++
		}
	}

	kept := out[:0]
	for _, c := range out {
		c.Text = strings.TrimSpace(c.Text)
		if c.Text != "" {
			kept = append(kept, c)
		}
	}
	return kept, nil
}

func hunkStart(header string) (int, int) {
	fields := strings.Fields(header)
	if len(fields) < 3 {
		return 0, 0
	}
	return start(fields[1]), start(fields[2])
}

func start(field string) int {
	n, _, _ := strings.Cut(field[1:], ",")
	v, _ := strconv.Atoi(n)
	return v
}
