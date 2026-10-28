package guard

import (
	"strings"
	"testing"
)

func TestCheckCommandsAreRefused(t *testing.T) {
	for _, command := range []string{
		"vitest run",
		"npx vitest run",
		"./node_modules/.bin/vitest",
		"pnpm exec tsc --noEmit",
		"pnpm test",
		"pnpm run lint",
		"pnpm -F @thom/folio-ui test",
		"pnpm --filter=web run typecheck",
		"pnpm --dir packages/folio-ui exec vitest run",
		"pnpm -r test",
		"npm test",
		"npm run test:unit -- --watch=false",
		"npm -w web run lint",
		"yarn lint",
		"bun test",
		"bunx jest",
		"go test ./...",
		"go -C apps/verify test ./...",
		"go vet ./...",
		"cd apps/verify && go test ./...",
		"FOO=1 BAR=2 vitest",
		"env CI=1 vitest run",
		"time pnpm test",
		"oxlint .",
		"eslint src",
		"biome check .",
		"golangci-lint run",
		"make test",
		"make -C apps/verify test",
		"make check",
		"just lint",
		"git status; go test ./...",
		"echo start && pnpm test | tail -5",
		"(cd web && pnpm lint)",
		"echo $(go vet ./...)",
		"sh -c 'go test ./...'",
		"bash -c \"pnpm run typecheck\"",
		"pnpm exec playwright test",
	} {
		if _, refused := Check(command); !refused {
			t.Errorf("%q: want refused", command)
		}
	}
}

func TestOtherCommandsAreAllowed(t *testing.T) {
	for _, command := range []string{
		"",
		`git commit -m "make go test pass; then vitest"`,
		"git commit -m 'pnpm test && go vet'",
		"grep -rn vitest .",
		"rg 'go test' apps",
		"pnpm install",
		"pnpm run build",
		"pnpm dev",
		"npm run checkout",
		"go build ./...",
		"go run ./cmd/verify --test a_test.go",
		"make build",
		"echo go test",
		"cat package.json",
		"biome format --write .",
		"folio-verify --goal 'fix' --format json",
		"folio-verify --test src/app.test.ts",
		"folio stop x - <<'EOF'\ngo test ./...\npnpm test\nEOF",
		"cat <<-EOF > notes.md\n\tvitest run\n\tEOF\necho done",
		"git log --oneline # go test later",
		"cat <<< 'go test'",
	} {
		if reason, refused := Check(command); refused {
			t.Errorf("%q: want allowed, got %q", command, reason)
		}
	}
}

func TestTheReasonNamesFolioVerify(t *testing.T) {
	reason, _ := Check("pnpm test")
	if !strings.Contains(reason, `folio-verify --goal "<what you changed>"`) || strings.Contains(reason, "\n") {
		t.Fatalf("reason %q", reason)
	}
}

func TestTheReasonGivesTheTestFile(t *testing.T) {
	for command, file := range map[string]string{
		"pnpm exec vitest run src/pages/a.test.tsx":            "src/pages/a.test.tsx",
		"npx jest web/b.spec.ts":                               "web/b.spec.ts",
		"go test ./internal/plan/plan_test.go":                 "./internal/plan/plan_test.go",
		"cd packages/ui && pnpm exec vitest run src/a.test.ts": "packages/ui/src/a.test.ts",
		"cd apps && cd web && npx jest b.spec.ts":              "apps/web/b.spec.ts",
		"cd /repo/web && vitest run src/c.test.ts":             "/repo/web/src/c.test.ts",
	} {
		reason, _ := Check(command)
		if !strings.Contains(reason, "folio-verify --test "+file) {
			t.Errorf("%q: reason %q", command, reason)
		}
	}
}
