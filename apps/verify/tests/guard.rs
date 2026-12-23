use folio_verify::guard::check;

#[test]
fn check_commands_are_refused() {
    for command in [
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
    ] {
        assert!(check(command).is_some(), "{command:?}: want refused");
    }
}

#[test]
fn other_commands_are_allowed() {
    for command in [
        "",
        r#"git commit -m "make go test pass; then vitest""#,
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
    ] {
        assert_eq!(check(command), None, "{command:?}: want allowed");
    }
}

#[test]
fn the_reason_names_folio_verify() {
    let reason = check("pnpm test").unwrap();

    assert!(
        reason.contains(r#"folio-verify --goal "<what you changed>""#),
        "{reason}"
    );
    assert!(!reason.contains('\n'));
}

#[test]
fn the_reason_gives_the_test_file() {
    for (command, file) in [
        (
            "pnpm exec vitest run src/pages/a.test.tsx",
            "src/pages/a.test.tsx",
        ),
        ("npx jest web/b.spec.ts", "web/b.spec.ts"),
        (
            "go test ./internal/plan/plan_test.go",
            "./internal/plan/plan_test.go",
        ),
        (
            "cd packages/ui && pnpm exec vitest run src/a.test.ts",
            "packages/ui/src/a.test.ts",
        ),
        (
            "cd apps && cd web && npx jest b.spec.ts",
            "apps/web/b.spec.ts",
        ),
        (
            "cd /repo/web && vitest run src/c.test.ts",
            "/repo/web/src/c.test.ts",
        ),
        ("node --test tests/example.test.ts", "tests/example.test.ts"),
    ] {
        let reason = check(command).unwrap_or_default();
        assert!(
            reason.contains(&format!("folio-verify --test {file}")),
            "{command:?}: reason {reason:?}"
        );
    }
}

#[test]
fn cargo_check_commands_are_refused() {
    for command in [
        "cargo test",
        "cargo t -p folio-verify",
        "cargo test -p folio-verify --test plan",
        "cargo clippy --all-targets -- -D warnings",
        "cargo check",
        "cargo c",
        "cargo +nightly test",
        "cargo --locked check",
        "cargo --config net.offline=true test",
        "cargo -Z unstable-options -C apps/verify test",
        "cargo nextest run",
        "cargo audit",
        "cargo deny check",
        "cd apps/verify && cargo test",
        "RUST_BACKTRACE=1 cargo test",
    ] {
        assert!(check(command).is_some(), "{command:?}: want refused");
    }
}

#[test]
fn other_cargo_commands_are_allowed() {
    for command in [
        "cargo build --release",
        "cargo fmt -p folio-verify",
        "cargo run -p folio-verify -- --test a.rs",
        "cargo --config build.jobs=4 build",
        "cargo add serde",
        "cargo tree -i libc",
        "cargo metadata --format-version 1",
        "cargo install --path apps/verify",
        "cargo",
    ] {
        assert_eq!(check(command), None, "{command:?}: want allowed");
    }
}
