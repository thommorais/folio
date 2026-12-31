use std::fs;

use folio_verify::plan::{Options, Status, Step, build, parse_checks, test_file};
use folio_verify::profile::{Check, Entry, Profile, UiServer};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn entry(check: Check, argv: &[&str], source: &str) -> Entry {
    Entry {
        check,
        argv: strings(argv),
        source: source.into(),
        hash: String::new(),
        paths: false,
        skip: false,
        file_argv: Vec::new(),
    }
}

fn repo_profile() -> Profile {
    Profile {
        required: None,
        entries: vec![
            entry(Check::Types, &["pnpm", "run", "typecheck"], "package.json"),
            Entry {
                paths: true,
                ..entry(
                    Check::Lint,
                    &["pnpm", "exec", "biome", "lint", "."],
                    "biome.json",
                )
            },
            entry(Check::Test, &["make", "test"], "Makefile"),
        ],
        ui: None,
    }
}

fn step(steps: &[Step], check: Check) -> Step {
    steps
        .iter()
        .find(|s| s.check == check)
        .cloned()
        .unwrap_or_else(|| panic!("no {check} step in {steps:?}"))
}

#[test]
fn every_check_is_listed_without_a_scope() {
    let steps = build(&repo_profile(), &Options::default());

    let checks: Vec<Check> = steps.iter().map(|s| s.check).collect();
    assert_eq!(checks, Check::ALL.to_vec());
    let types = step(&steps, Check::Types);
    assert_eq!(types.status, Status::Pending);
    assert_eq!(types.argv, strings(&["pnpm", "run", "typecheck"]));
    for check in [Check::Ui, Check::Security] {
        assert_eq!(step(&steps, check).status, Status::NotConfigured, "{check}");
    }
}

#[test]
fn scope_and_skip() {
    let steps = build(
        &repo_profile(),
        &Options {
            scope: vec![Check::Types, Check::Lint],
            skip: vec![Check::Lint],
            ..Options::default()
        },
    );

    assert_eq!(steps.len(), 2);
    let lint = step(&steps, Check::Lint);
    assert_eq!(lint.status, Status::Skipped);
    assert_eq!(lint.reason, "--skip");
    assert_eq!(step(&steps, Check::Types).status, Status::Pending);
}

#[test]
fn changed_only_passes_files_to_tools_that_take_paths() {
    let steps = build(
        &repo_profile(),
        &Options {
            changed_only: true,
            changed: strings(&["src/a.tsx", "README.md", "src/b.ts"]),
            ..Options::default()
        },
    );

    let lint = step(&steps, Check::Lint);
    assert_eq!(
        lint.argv,
        strings(&["pnpm", "exec", "biome", "lint", "src/a.tsx", "src/b.ts"])
    );
    assert!(lint.changed_only);
    let types = step(&steps, Check::Types);
    assert!(!types.changed_only);
    assert_eq!(
        types.reason,
        "the command does not take file paths, so it ran on the whole repo"
    );
}

#[test]
fn changed_only_skips_a_tool_with_nothing_to_check() {
    let steps = build(
        &repo_profile(),
        &Options {
            changed_only: true,
            changed: strings(&["README.md"]),
            ..Options::default()
        },
    );

    let lint = step(&steps, Check::Lint);
    assert_eq!(lint.status, Status::Skipped);
    assert_eq!(lint.reason, "no changed files this check covers");
}

#[test]
fn parse_checks_reads_a_comma_list() {
    assert_eq!(
        parse_checks("types, lint,test").unwrap(),
        vec![Check::Types, Check::Lint, Check::Test]
    );
    assert_eq!(
        parse_checks("types,format").unwrap_err().to_string(),
        r#"unknown check "format"; use types, lint, test, ui, security"#
    );
    assert!(parse_checks("").unwrap().is_empty());
}

#[test]
fn an_override_skip_and_a_declared_ui() {
    let profile = Profile {
        required: None,
        entries: vec![Entry {
            skip: true,
            ..entry(Check::Test, &[], ".verify.yaml")
        }],
        ui: Some(UiServer {
            dev_server: strings(&["sh", "-c", "pnpm dev"]),
            url: "http://localhost:5173".into(),
            source: ".verify.yaml".into(),
            hash: String::new(),
        }),
    };

    let steps = build(
        &profile,
        &Options {
            scope: vec![Check::Test, Check::Ui],
            ..Options::default()
        },
    );

    let test = step(&steps, Check::Test);
    assert_eq!(test.status, Status::Skipped);
    assert_eq!(test.reason, ".verify.yaml");
    assert_eq!(test.source, ".verify.yaml");
    let ui = step(&steps, Check::Ui);
    assert_eq!(ui.status, Status::Pending);
    assert_eq!(ui.url, "http://localhost:5173");
    assert_eq!(ui.argv, strings(&["sh", "-c", "pnpm dev"]));
    assert_eq!(ui.source, ".verify.yaml");
}

#[test]
fn changed_files_are_appended_when_the_command_has_no_dot_path() {
    let profile = Profile {
        required: None,
        entries: vec![Entry {
            paths: true,
            ..entry(Check::Lint, &["pnpm", "exec", "eslint"], ".verify.yaml")
        }],
        ui: None,
    };

    let steps = build(
        &profile,
        &Options {
            changed_only: true,
            changed: strings(&["src/a.ts"]),
            ..Options::default()
        },
    );

    assert_eq!(
        step(&steps, Check::Lint).argv,
        strings(&["pnpm", "exec", "eslint", "src/a.ts"])
    );
}

#[test]
fn one_test_file_runs_through_the_file_argv() {
    let profile = Profile {
        required: None,
        entries: vec![Entry {
            file_argv: strings(&["pnpm", "run", "test"]),
            ..entry(Check::Test, &["pnpm", "run", "test"], "package.json")
        }],
        ui: None,
    };
    let dir = tempfile::tempdir().unwrap();

    let s = test_file(&profile, dir.path(), "src/app.test.ts").unwrap();

    assert_eq!(s.status, Status::Pending);
    assert_eq!(s.file, "src/app.test.ts");
    assert_eq!(s.argv, strings(&["pnpm", "run", "test", "src/app.test.ts"]));
}

#[test]
fn one_go_test_file_runs_its_package() {
    let root = tempfile::tempdir().unwrap();
    for dir in ["internal/plan", "tools/gen"] {
        fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    for module in ["go.mod", "tools/go.mod"] {
        fs::write(root.path().join(module), "module x\n").unwrap();
    }

    for (file, want, source) in [
        (
            "internal/plan/plan_test.go",
            vec!["go", "test", "./internal/plan"],
            "go.mod",
        ),
        ("main_test.go", vec!["go", "test", "."], "go.mod"),
        (
            "tools/gen/gen_test.go",
            vec!["go", "-C", "tools", "test", "./gen"],
            "tools/go.mod",
        ),
    ] {
        let s = test_file(&repo_profile(), root.path(), file).unwrap();
        assert_eq!(s.argv, strings(&want), "{file}");
        assert_eq!(s.source, source, "{file}");
    }
}

#[test]
fn one_test_file_needs_a_command_that_takes_it() {
    let dir = tempfile::tempdir().unwrap();

    let err = test_file(&repo_profile(), dir.path(), "src/app.test.ts").unwrap_err();
    assert!(err.to_string().contains("paths: true"), "{err}");

    let err = test_file(&Profile::default(), dir.path(), "src/app.test.ts").unwrap_err();
    assert!(err.to_string().contains("not configured"), "{err}");

    let err = test_file(&repo_profile(), dir.path(), "plan_test.go").unwrap_err();
    assert!(err.to_string().contains("go.mod"), "{err}");

    let skipped = Profile {
        required: None,
        entries: vec![Entry {
            skip: true,
            ..entry(Check::Test, &[], ".verify.yaml")
        }],
        ui: None,
    };
    let err = test_file(&skipped, dir.path(), "src/app.test.ts").unwrap_err();
    assert!(err.to_string().contains("skip"), "{err}");
}
