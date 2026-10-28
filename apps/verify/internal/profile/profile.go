package profile

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
)

type Check string

const (
	Lint     Check = "lint"
	Types    Check = "types"
	Test     Check = "test"
	UI       Check = "ui"
	Security Check = "security"
)

var Checks = []Check{Types, Lint, Test, UI, Security}

var names = map[Check][]string{
	Types: {"typecheck", "type-check", "types", "check-types", "tsc"},
	Lint:  {"lint"},
	Test:  {"test"},
}

type Entry struct {
	Check    Check    `json:"check"`
	Argv     []string `json:"argv"`
	Source   string   `json:"source"`
	Hash     string   `json:"hash"`
	Paths    bool     `json:"paths,omitempty"`
	Skip     bool     `json:"skip,omitempty"`
	FileArgv []string `json:"file_argv,omitempty"`
}

type Profile struct {
	Entries []Entry   `json:"entries"`
	UI      *UIServer `json:"ui,omitempty"`
}

func (p Profile) Entry(check Check) (Entry, bool) {
	for _, e := range p.Entries {
		if e.Check == check {
			return e, true
		}
	}
	return Entry{}, false
}

func (p Profile) Stale(dir string) bool {
	for _, e := range p.Entries {
		if hash, ok := hashFile(dir, e.Source); !ok || hash != e.Hash {
			return true
		}
	}
	return false
}

type tool struct {
	check  Check
	files  []string
	argv   []string
	paths  bool
	inNode bool
	file   bool
}

var tools = []tool{
	{Lint, []string{"biome.json", "biome.jsonc"}, []string{"biome", "lint", "."}, true, true, false},
	{Lint, []string{"eslint.config.js", "eslint.config.mjs", "eslint.config.cjs", "eslint.config.ts", "eslint.config.mts", "eslint.config.cts", ".eslintrc", ".eslintrc.js", ".eslintrc.cjs", ".eslintrc.json", ".eslintrc.yml", ".eslintrc.yaml"}, []string{"eslint", "."}, true, true, false},
	{Lint, []string{".golangci.yml", ".golangci.yaml", ".golangci.toml", ".golangci.json"}, []string{"golangci-lint", "run", "./..."}, false, false, false},
	{Types, []string{"tsconfig.json"}, []string{"tsc", "--noEmit", "-p", "tsconfig.json"}, false, true, false},
	{Test, []string{"vitest.config.ts", "vitest.config.mts", "vitest.config.cts", "vitest.config.js", "vitest.config.mjs", "vitest.config.cjs"}, []string{"vitest", "run"}, false, true, true},
	{Test, []string{"jest.config.js", "jest.config.ts", "jest.config.mjs", "jest.config.cjs", "jest.config.json"}, []string{"jest"}, false, true, true},
}

func Discover(dir string) Profile {
	var p Profile
	add := func(e Entry) {
		if _, taken := p.Entry(e.Check); !taken {
			p.Entries = append(p.Entries, e)
		}
	}
	pm, node := packageManager(dir)
	if node {
		scripts, hash := packageScripts(dir)
		declared := map[string]bool{}
		for name := range scripts {
			declared[name] = true
		}
		for _, check := range Checks {
			if name, ok := firstName(check, declared); ok {
				e := Entry{Check: check, Argv: []string{pm.run, "run", name}, Source: "package.json", Hash: hash}
				if check == Test && runsOneFile(scripts[name]) {
					e.FileArgv = slices.Clone(e.Argv)
					if pm.run == "npm" {
						e.FileArgv = append(e.FileArgv, "--")
					}
				}
				add(e)
			}
		}
	}
	for _, source := range []struct {
		file   string
		runner string
		parse  func(string) map[string]bool
	}{
		{"Makefile", "make", makeTargets},
		{"justfile", "just", justRecipes},
	} {
		raw, err := os.ReadFile(filepath.Join(dir, source.file))
		if err != nil {
			continue
		}
		targets := source.parse(string(raw))
		for _, check := range Checks {
			if name, ok := firstName(check, targets); ok {
				add(Entry{Check: check, Argv: []string{source.runner, name}, Source: source.file, Hash: digest(raw)})
			}
		}
	}
	for _, t := range tools {
		if t.inNode && !node {
			continue
		}
		for _, file := range t.files {
			hash, ok := hashFile(dir, file)
			if !ok {
				continue
			}
			argv := t.argv
			if t.inNode {
				argv = append(append([]string{}, pm.exec...), t.argv...)
			}
			e := Entry{Check: t.check, Argv: argv, Source: file, Hash: hash, Paths: t.paths}
			if t.file {
				e.FileArgv = argv
			}
			add(e)
			break
		}
	}
	return p
}

type manager struct {
	run  string
	exec []string
}

var managers = map[string]manager{
	"npm":  {"npm", []string{"npm", "exec", "--no", "--"}},
	"pnpm": {"pnpm", []string{"pnpm", "exec"}},
	"yarn": {"yarn", []string{"yarn", "run"}},
	"bun":  {"bun", []string{"bun", "run"}},
}

var lockfiles = []struct{ file, manager string }{
	{"pnpm-lock.yaml", "pnpm"},
	{"yarn.lock", "yarn"},
	{"bun.lock", "bun"},
	{"bun.lockb", "bun"},
	{"package-lock.json", "npm"},
}

func packageManager(dir string) (manager, bool) {
	if _, err := os.Stat(filepath.Join(dir, "package.json")); err != nil {
		return manager{}, false
	}
	for level := dir; ; level = filepath.Dir(level) {
		if m, ok := declaredManager(level); ok {
			return m, true
		}
		if _, err := os.Stat(filepath.Join(level, ".git")); err == nil || filepath.Dir(level) == level {
			return managers["npm"], true
		}
	}
}

func declaredManager(dir string) (manager, bool) {
	if raw, err := os.ReadFile(filepath.Join(dir, "package.json")); err == nil {
		var pkg struct {
			PackageManager string `json:"packageManager"`
		}
		_ = json.Unmarshal(raw, &pkg)
		if name, _, _ := strings.Cut(pkg.PackageManager, "@"); name != "" {
			if m, ok := managers[name]; ok {
				return m, true
			}
		}
	}
	for _, lock := range lockfiles {
		if _, err := os.Stat(filepath.Join(dir, lock.file)); err == nil {
			return managers[lock.manager], true
		}
	}
	return manager{}, false
}

func runsOneFile(script string) bool {
	fields := strings.Fields(script)
	return len(fields) > 0 && (fields[0] == "vitest" || fields[0] == "jest")
}

func packageScripts(dir string) (map[string]string, string) {
	raw, err := os.ReadFile(filepath.Join(dir, "package.json"))
	if err != nil {
		return nil, ""
	}
	var pkg struct {
		Scripts map[string]string `json:"scripts"`
	}
	_ = json.Unmarshal(raw, &pkg)
	return pkg.Scripts, digest(raw)
}

var makeTarget = regexp.MustCompile(`^([A-Za-z0-9][A-Za-z0-9_.-]*)\s*:([^=]|$)`)

func makeTargets(content string) map[string]bool {
	targets := map[string]bool{}
	scanner := bufio.NewScanner(strings.NewReader(content))
	for scanner.Scan() {
		if m := makeTarget.FindStringSubmatch(scanner.Text()); m != nil {
			targets[m[1]] = true
		}
	}
	return targets
}

var justRecipe = regexp.MustCompile(`^@?([A-Za-z_][A-Za-z0-9_-]*)(\s[^:=]*)?:([^=]|$)`)

func justRecipes(content string) map[string]bool {
	recipes := map[string]bool{}
	scanner := bufio.NewScanner(strings.NewReader(content))
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "set ") || strings.HasPrefix(line, "export ") || strings.HasPrefix(line, "alias ") {
			continue
		}
		if m := justRecipe.FindStringSubmatch(line); m != nil {
			recipes[m[1]] = true
		}
	}
	return recipes
}

func firstName(check Check, declared map[string]bool) (string, bool) {
	for _, name := range names[check] {
		if declared[name] {
			return name, true
		}
	}
	return "", false
}

func hashFile(dir, name string) (string, bool) {
	raw, err := os.ReadFile(filepath.Join(dir, name))
	if err != nil {
		return "", false
	}
	return digest(raw), true
}

func digest(raw []byte) string {
	h := sha256.Sum256(raw)
	return hex.EncodeToString(h[:])
}
