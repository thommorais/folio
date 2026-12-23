use std::fs;

use folio_verify::profile::{Check, Entry, OVERRIDE_FILE, Profile, discover, load};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

fn repo(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, content) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    dir
}

fn entry(profile: &Profile, check: Check) -> Entry {
    profile
        .entry(check)
        .cloned()
        .unwrap_or_else(|| panic!("no {check} entry in {:?}", profile.entries))
}

fn sum(content: &str) -> String {
    Sha256::digest(content)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn scripts_run_through_the_declared_package_manager() {
    let pkg = r#"{"packageManager":"pnpm@9.1.0","scripts":{"lint":"biome lint .","typecheck":"tsc -b","test":"vitest run","build":"vite build"}}"#;
    let dir = repo(&[("package.json", pkg), ("pnpm-lock.yaml", "")]);
    let profile = discover(dir.path());

    for (check, want) in [
        (Check::Lint, ["pnpm", "run", "lint"]),
        (Check::Types, ["pnpm", "run", "typecheck"]),
        (Check::Test, ["pnpm", "run", "test"]),
    ] {
        let e = entry(&profile, check);
        assert_eq!(e.argv, argv(&want), "{check}");
        assert_eq!(e.source, "package.json");
        assert_eq!(e.hash, sum(pkg));
    }
    assert_eq!(profile.entries.len(), 3, "{:?}", profile.entries);
}

#[test]
fn the_package_manager_comes_from_the_lockfile() {
    for (lock, want) in [
        ("yarn.lock", ["yarn", "run", "test"]),
        ("bun.lock", ["bun", "run", "test"]),
        ("package-lock.json", ["npm", "run", "test"]),
        ("", ["npm", "run", "test"]),
    ] {
        let mut files = vec![("package.json", r#"{"scripts":{"test":"x"}}"#)];
        if !lock.is_empty() {
            files.push((lock, ""));
        }
        let dir = repo(&files);
        assert_eq!(
            entry(&discover(dir.path()), Check::Test).argv,
            argv(&want),
            "lock {lock:?}"
        );
    }
}

#[test]
fn typescript_names_follow_the_fixed_list() {
    for name in ["typecheck", "type-check", "types", "check-types", "tsc"] {
        let dir = repo(&[(
            "package.json",
            &format!(r#"{{"scripts":{{"{name}":"tsc"}}}}"#),
        )]);
        let got = entry(&discover(dir.path()), Check::Types).argv;
        assert_eq!(got.last().unwrap(), name);
    }
    let dir = repo(&[("package.json", r#"{"scripts":{"check":"tsc && eslint"}}"#)]);
    assert!(discover(dir.path()).entries.is_empty());
}

#[test]
fn makefile_and_justfile_targets() {
    let makefile = ".PHONY: test lint\nGO ?= go\nX := y\n\ntest:\n\t$(GO) test ./...\n\nlint: deps\n\tgolangci-lint run\n\ncheck:\n\tgofmt -l .\n";
    let dir = repo(&[("go.mod", "module x"), ("Makefile", makefile)]);
    let profile = discover(dir.path());
    let test = entry(&profile, Check::Test);
    assert_eq!(test.argv, argv(&["make", "test"]));
    assert_eq!(test.source, "Makefile");
    assert_eq!(test.hash, sum(makefile));
    assert_eq!(entry(&profile, Check::Lint).argv, argv(&["make", "lint"]));
    assert!(profile.entry(Check::Types).is_none());

    let justfile = "set shell := [\"bash\", \"-c\"]\n\n# run tests\ntest *args:\n    go test ./... {{args}}\n\n@typecheck:\n    tsc\n";
    let dir = repo(&[("justfile", justfile)]);
    let profile = discover(dir.path());
    assert_eq!(entry(&profile, Check::Test).argv, argv(&["just", "test"]));
    assert_eq!(
        entry(&profile, Check::Types).argv,
        argv(&["just", "typecheck"])
    );
}

#[test]
fn scripts_win_over_targets_and_targets_over_configs() {
    let dir = repo(&[
        ("package.json", r#"{"scripts":{"lint":"eslint ."}}"#),
        ("Makefile", "lint:\n\tx\ntest:\n\tx\n"),
        ("biome.json", "{}"),
        ("tsconfig.json", "{}"),
    ]);
    let profile = discover(dir.path());

    assert_eq!(entry(&profile, Check::Lint).source, "package.json");
    assert_eq!(entry(&profile, Check::Test).source, "Makefile");
    assert_eq!(entry(&profile, Check::Types).source, "tsconfig.json");
}

type ToolCase<'a> = (
    &'a [(&'a str, &'a str)],
    Check,
    &'a [&'a str],
    &'a str,
    bool,
);

#[test]
fn tool_configs_imply_their_own_command() {
    let cases: &[ToolCase] = &[
        (
            &[
                ("package.json", "{}"),
                ("pnpm-lock.yaml", ""),
                ("biome.jsonc", "{}"),
            ],
            Check::Lint,
            &["pnpm", "exec", "biome", "lint", "."],
            "biome.jsonc",
            true,
        ),
        (
            &[("package.json", "{}"), ("eslint.config.mjs", "")],
            Check::Lint,
            &["npm", "exec", "--no", "--", "eslint", "."],
            "eslint.config.mjs",
            true,
        ),
        (
            &[("package.json", "{}"), (".eslintrc.json", "{}")],
            Check::Lint,
            &["npm", "exec", "--no", "--", "eslint", "."],
            ".eslintrc.json",
            true,
        ),
        (
            &[("go.mod", "module x"), (".golangci.yml", "")],
            Check::Lint,
            &["golangci-lint", "run", "./..."],
            ".golangci.yml",
            false,
        ),
        (
            &[
                ("package.json", "{}"),
                ("yarn.lock", ""),
                ("tsconfig.json", "{}"),
            ],
            Check::Types,
            &["yarn", "run", "tsc", "--noEmit", "-p", "tsconfig.json"],
            "tsconfig.json",
            false,
        ),
        (
            &[
                ("package.json", "{}"),
                ("bun.lock", ""),
                ("vitest.config.ts", ""),
            ],
            Check::Test,
            &["bun", "run", "vitest", "run"],
            "vitest.config.ts",
            false,
        ),
        (
            &[("package.json", "{}"), ("jest.config.js", "")],
            Check::Test,
            &["npm", "exec", "--no", "--", "jest"],
            "jest.config.js",
            false,
        ),
    ];
    for (files, check, want, source, paths) in cases {
        let dir = repo(files);
        let e = entry(&discover(dir.path()), *check);
        assert_eq!(e.argv, argv(want), "{files:?}");
        assert_eq!(e.source, *source, "{files:?}");
        assert_eq!(e.paths, *paths, "{files:?}");
    }
}

#[test]
fn js_configs_need_a_package_json() {
    let dir = repo(&[("tsconfig.json", "{}"), ("biome.json", "{}")]);
    assert!(discover(dir.path()).entries.is_empty());
}

#[test]
fn the_profile_is_stale_when_a_source_changes() {
    let dir = repo(&[("Makefile", "test:\n\tx\n")]);
    let profile = discover(dir.path());
    assert!(!profile.stale(dir.path()));

    fs::write(dir.path().join("Makefile"), "test:\n\ty\n").unwrap();

    assert!(profile.stale(dir.path()));
}

#[test]
fn the_package_manager_is_found_at_the_workspace_root() {
    let root = repo(&[
        ("package.json", r#"{"packageManager":"pnpm@9.0.0"}"#),
        ("apps/web/package.json", r#"{"scripts":{"test":"vitest"}}"#),
    ]);
    fs::create_dir(root.path().join(".git")).unwrap();

    let got = entry(&discover(&root.path().join("apps/web")), Check::Test).argv;

    assert_eq!(got, argv(&["pnpm", "run", "test"]));
}

#[test]
fn the_package_manager_search_stops_at_the_git_root() {
    let outer = repo(&[
        ("pnpm-lock.yaml", ""),
        ("repo/package.json", r#"{"scripts":{"test":"x"}}"#),
    ]);
    fs::create_dir(outer.path().join("repo/.git")).unwrap();

    let got = entry(&discover(&outer.path().join("repo")), Check::Test).argv;

    assert_eq!(got, argv(&["npm", "run", "test"]));
}

#[test]
fn a_test_script_that_runs_vitest_or_jest_takes_one_file() {
    for (pkg, lock, want) in [
        (
            r#"{"scripts":{"test":"vitest"}}"#,
            "pnpm-lock.yaml",
            vec!["pnpm", "run", "test"],
        ),
        (
            r#"{"scripts":{"test":"jest --ci"}}"#,
            "package-lock.json",
            vec!["npm", "run", "test", "--"],
        ),
        (
            r#"{"scripts":{"test":"make test"}}"#,
            "pnpm-lock.yaml",
            vec![],
        ),
    ] {
        let dir = repo(&[("package.json", pkg), (lock, "")]);
        assert_eq!(
            entry(&discover(dir.path()), Check::Test).file_argv,
            argv(&want),
            "{pkg}"
        );
    }
}

#[test]
fn a_test_tool_config_takes_one_file() {
    let dir = repo(&[
        ("package.json", "{}"),
        ("pnpm-lock.yaml", ""),
        ("vitest.config.ts", ""),
    ]);

    assert_eq!(
        entry(&discover(dir.path()), Check::Test).file_argv,
        argv(&["pnpm", "exec", "vitest", "run"])
    );
}

#[test]
fn an_override_takes_one_file_only_with_paths() {
    for (file, want) in [
        (
            "checks:\n  test:\n    run: [bun, test]\n    paths: true\n",
            vec!["bun", "test"],
        ),
        ("checks:\n  test:\n    run: [bun, test]\n", vec![]),
    ] {
        let dir = repo(&[
            ("package.json", r#"{"scripts":{"test":"vitest"}}"#),
            (OVERRIDE_FILE, file),
        ]);
        let profile = load(dir.path()).unwrap();
        assert_eq!(
            entry(&profile, Check::Test).file_argv,
            argv(&want),
            "{file:?}"
        );
    }
}

#[test]
fn overrides_replace_discovered_entries() {
    let file = "checks:\n  lint:\n    run: make check && echo done\n  types:\n    run: [pnpm, exec, tsc, --noEmit]\n";
    let dir = repo(&[
        ("Makefile", "lint:\n\tx\n"),
        ("package.json", r#"{"scripts":{"typecheck":"tsc"}}"#),
        (".verify.yaml", file),
    ]);
    let profile = load(dir.path()).unwrap();

    let lint = entry(&profile, Check::Lint);
    assert_eq!(lint.argv, argv(&["sh", "-c", "make check && echo done"]));
    assert_eq!(lint.source, ".verify.yaml");
    assert_eq!(lint.hash, sum(file));
    assert!(!lint.paths);
    assert_eq!(
        entry(&profile, Check::Types).argv,
        argv(&["pnpm", "exec", "tsc", "--noEmit"])
    );
}

#[test]
fn overrides_add_skip_and_take_paths() {
    let dir = repo(&[
        ("Makefile", "test:\n\tx\n"),
        (
            ".verify.yaml",
            "checks:\n  test:\n    skip: true\n  security:\n    run: pnpm audit --prod\n  lint:\n    run: [pnpm, exec, eslint, .]\n    paths: true\n",
        ),
    ]);
    let profile = load(dir.path()).unwrap();

    let test = entry(&profile, Check::Test);
    assert!(test.skip);
    assert_eq!(test.source, ".verify.yaml");
    assert_eq!(
        entry(&profile, Check::Security).argv,
        argv(&["sh", "-c", "pnpm audit --prod"])
    );
    assert!(entry(&profile, Check::Lint).paths);
}

#[test]
fn overrides_hold_the_ui_dev_server() {
    let dir = repo(&[(
        ".verify.yaml",
        "ui:\n  dev_server: pnpm dev\n  url: http://localhost:5173\n",
    )]);
    let profile = load(dir.path()).unwrap();

    let ui = profile.ui.unwrap();
    assert_eq!(ui.dev_server, argv(&["sh", "-c", "pnpm dev"]));
    assert_eq!(ui.url, "http://localhost:5173");
    assert_eq!(ui.source, ".verify.yaml");
    assert!(profile.entries.iter().all(|e| e.check != Check::Ui));
}

#[test]
fn no_override_file_is_discovery_alone() {
    let dir = repo(&[("Makefile", "test:\n\tx\n")]);

    let profile = load(dir.path()).unwrap();

    assert_eq!(profile, discover(dir.path()));
    assert!(profile.ui.is_none());
}

#[test]
fn an_empty_override_file_is_discovery_alone() {
    let dir = repo(&[("Makefile", "test:\n\tx\n"), (".verify.yaml", "")]);

    assert_eq!(load(dir.path()).unwrap(), discover(dir.path()));
}

#[test]
fn invalid_overrides_are_rejected() {
    for (file, want) in [
        ("checks:\n  lint:\n    command: make lint\n", "command"),
        (
            "checks:\n  format:\n    run: prettier .\n",
            r#"unknown check "format""#,
        ),
        (
            "checks:\n  ui:\n    run: pnpm dev\n",
            "configure the UI check under ui:, not checks:",
        ),
        (
            "checks:\n  lint:\n    run: make lint\n    skip: true\n",
            "lint: use run or skip, not both",
        ),
        (
            "checks:\n  lint:\n    paths: true\n",
            "lint: needs run or skip",
        ),
        (
            "checks:\n  lint:\n    run: eslint .\n    paths: true\n",
            "lint: paths needs run as a list",
        ),
        (
            "ui:\n  dev_server: pnpm dev\n",
            "ui: needs dev_server and url",
        ),
        ("checks:\n  lint:\n    run: [\n", ".verify.yaml"),
        ("checks:\n  lint:\n    run: []\n", "lint: needs run or skip"),
        (
            "checks:\n  lint:\n    run: {a: b}\n",
            "run must be a string or a list",
        ),
        ("surprise: true\n", "surprise"),
    ] {
        let dir = repo(&[(".verify.yaml", file)]);
        let err = load(dir.path()).unwrap_err().to_string();
        assert!(
            err.contains(want),
            "file {file:?}: err {err}, want {want:?}"
        );
        assert!(err.starts_with(".verify.yaml"), "{err}");
    }
}

#[test]
fn a_profile_entry_serializes_like_go() {
    let dir = repo(&[("Makefile", "test:\n\tx\n")]);
    let profile = discover(dir.path());

    let json = serde_json::to_string(&profile).unwrap();

    assert_eq!(
        json,
        format!(
            r#"{{"entries":[{{"check":"test","argv":["make","test"],"source":"Makefile","hash":"{}"}}]}}"#,
            sum("test:\n\tx\n")
        )
    );
}
