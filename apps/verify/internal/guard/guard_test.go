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
		"node --test",
		"node --experimental-strip-types --test tests/example.test.ts",
		"node --test=tests/example.test.ts",
		"node --test-only --test tests/example.test.ts",
		"pnpm exec node --test tests/example.test.ts",
		"node --import tsx --test tests/example.test.ts",
		"node --test-reporter spec --test tests/example.test.ts",
		"nx test web",
		"pnpm nx lint web",
		"pnpm exec nx typecheck web",
		"npx nx run web:test",
		"nx run web:test:ci",
		"nx run-many -t build test:run -p web",
		"nx run-many --targets=build,lint,typecheck --all",
		"nx affected --target test",
		"nx affected -t=types,lint",
		"nx run-many --target=check-types",
		"nx run web:check",
		"yarn nx affected --targets test:unit,lint --base main",
		"bunx nx run-many -t build --targets lint",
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
		"node app.js --test",
		"node --test-reporter spec app.js",
		"node -e 'console.log(1)' --test",
		"pnpm nx build web",
		"nx run web:build",
		"nx run-many -t build,dev -p test",
		"nx graph --focus test",
		"nx show project test",
		"node --require --test app.js",
		"nx run-many -t build -- --target test",
		"nx run-many -p test -t build",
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
		"node --test tests/example.test.ts":                    "tests/example.test.ts",
	} {
		reason, _ := Check(command)
		if !strings.Contains(reason, "folio-verify --test "+file) {
			t.Errorf("%q: reason %q", command, reason)
		}
	}
}
