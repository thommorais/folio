use std::fs;
use std::path::Path;

use folio_verify::llm::{Evidence, Proposal};
use folio_verify::profile::{Check, OVERRIDE_FILE, load};
use folio_verify::propose::{ground, judgment, write};
use tempfile::TempDir;

const PKG: &str = "{\n  \"devDependencies\": {\n    \"eslint\": \"^9.0.0\"\n  }\n}\n";

fn repo(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, body) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
    dir
}

fn evidence(file: &str, line: i64, text: &str) -> Evidence {
    Evidence {
        file: file.into(),
        line,
        text: text.into(),
    }
}

fn lint(evidence: Vec<Evidence>) -> Proposal {
    Proposal {
        check: "lint".into(),
        run: ["pnpm", "exec", "eslint", "."].map(String::from).to_vec(),
        paths: true,
        reason: "The repo uses eslint.".into(),
        evidence,
    }
}

fn wanted(checks: &[&str]) -> Vec<String> {
    checks.iter().map(|c| c.to_string()).collect()
}

fn read(dir: &Path) -> String {
    fs::read_to_string(dir.join(OVERRIDE_FILE)).unwrap()
}

#[test]
fn ground_keeps_proposals_whose_evidence_is_in_the_repo() {
    let dir = repo(&[("package.json", PKG)]);

    let (kept, notes) = ground(
        dir.path(),
        &wanted(&["lint"]),
        vec![lint(vec![evidence(
            "package.json",
            3,
            r#""eslint": "^9.0.0""#,
        )])],
    );

    assert_eq!(kept.len(), 1);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn ground_drops_evidence_that_does_not_match_the_file() {
    let dir = repo(&[("package.json", PKG)]);
    let absolute = dir.path().join("package.json").display().to_string();
    for item in [
        evidence("package.json", 2, r#""eslint": "^9.0.0""#),
        evidence("package.json", 40, r#""eslint""#),
        evidence("eslint.config.js", 1, "export default"),
        evidence("../package.json", 3, r#""eslint""#),
        evidence(&absolute, 3, r#""eslint""#),
        evidence("package.json", 3, "  "),
        evidence("package.json", 0, r#""eslint""#),
        evidence("package.json", -1, r#""eslint""#),
        evidence("package.json", 3, "eslint version 9"),
    ] {
        let (kept, notes) = ground(
            dir.path(),
            &wanted(&["lint"]),
            vec![lint(vec![item.clone()])],
        );

        assert!(kept.is_empty(), "{item:?}");
        assert_eq!(
            notes,
            ["The lint proposal was dropped: no evidence matches a line in the repository."],
            "{item:?}"
        );
    }
}

#[test]
fn ground_keeps_only_the_grounded_evidence() {
    let dir = repo(&[("package.json", PKG)]);

    let (kept, _) = ground(
        dir.path(),
        &wanted(&["lint"]),
        vec![lint(vec![
            evidence("package.json", 3, r#""eslint": "^9.0.0""#),
            evidence("nope.json", 1, "x"),
        ])],
    );

    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].evidence.len(), 1);
    assert_eq!(kept[0].evidence[0].file, "package.json");
}

#[test]
fn ground_drops_proposals_for_checks_not_asked_or_without_a_command() {
    let dir = repo(&[("package.json", PKG)]);
    let item = evidence("package.json", 3, r#""eslint""#);
    let as_shell = Proposal {
        run: ["/bin/sh", "-c", "eslint ."].map(String::from).to_vec(),
        ..lint(vec![item.clone()])
    };
    let empty = Proposal {
        run: Vec::new(),
        ..lint(vec![item.clone()])
    };
    let other = Proposal {
        check: "test".into(),
        ..lint(vec![item])
    };

    let (kept, notes) = ground(dir.path(), &wanted(&["lint"]), vec![as_shell, empty, other]);

    assert!(kept.is_empty());
    assert_eq!(
        notes,
        [
            "The lint proposal was dropped: it runs a shell.",
            "The lint proposal was dropped: it has no command.",
            "The test proposal was dropped: folio-verify did not ask for this check.",
        ]
    );
}

#[test]
fn the_judgment_carries_the_snippet_and_the_evidence() {
    let p = lint(vec![
        evidence("package.json", 3, r#""eslint": "^9.0.0""#),
        evidence(".github/workflows/ci.yml", 12, "pnpm lint"),
    ]);

    let j = judgment(&p);

    assert_eq!(j.kind, "proposal");
    assert_eq!(j.check, "lint");
    assert_eq!(j.verdict, "The repo uses eslint.");
    assert_eq!(
        j.lines,
        [
            "checks:",
            "  lint:",
            "    run: [pnpm, exec, eslint, .]",
            "    paths: true"
        ]
    );
    assert_eq!(j.evidence, "package.json:3, .github/workflows/ci.yml:12");
}

#[test]
fn the_snippet_quotes_arguments_that_yaml_would_misread() {
    let p = Proposal {
        check: "test".into(),
        run: ["go", "test", "-run", "Foo, Bar", "#x", "true", ""]
            .map(String::from)
            .to_vec(),
        paths: false,
        reason: "r".into(),
        evidence: Vec::new(),
    };

    let j = judgment(&p);

    assert_eq!(
        j.lines[2],
        r##"    run: [go, test, -run, "Foo, Bar", "#x", "true", ""]"##
    );
}

#[test]
fn write_creates_a_verify_yaml_that_loads() {
    let dir = repo(&[("package.json", PKG)]);

    let (written, notes) = write(
        dir.path(),
        &[lint(vec![evidence("package.json", 3, r#""eslint""#)])],
    )
    .unwrap();

    assert_eq!(written, ["lint"]);
    assert!(notes.is_empty());
    let profile = load(dir.path()).unwrap();
    let e = profile.entry(Check::Lint).unwrap();
    assert_eq!(e.argv, ["pnpm", "exec", "eslint", "."]);
    assert!(e.paths);
    assert_eq!(e.source, OVERRIDE_FILE);
}

#[test]
fn write_keeps_what_verify_yaml_already_holds() {
    let existing = "# team config\nchecks:\n  lint:\n    run: make lint # ours\nui:\n  dev_server: pnpm dev\n  url: http://localhost:5173\n";
    let dir = repo(&[("package.json", PKG), (OVERRIDE_FILE, existing)]);
    let types = Proposal {
        check: "types".into(),
        run: ["pnpm", "exec", "tsc", "--noEmit"]
            .map(String::from)
            .to_vec(),
        paths: false,
        reason: "r".into(),
        evidence: vec![evidence("package.json", 1, "{")],
    };

    let (written, notes) = write(
        dir.path(),
        &[
            lint(vec![evidence("package.json", 3, r#""eslint""#)]),
            types,
        ],
    )
    .unwrap();

    assert_eq!(written, ["types"]);
    assert_eq!(
        notes,
        [".verify.yaml already configures lint, so its proposal was not written."]
    );
    assert_eq!(
        read(dir.path()),
        "# team config\nchecks:\n  lint:\n    run: make lint # ours\n  types:\n    run: [pnpm, exec, tsc, --noEmit]\nui:\n  dev_server: pnpm dev\n  url: http://localhost:5173\n"
    );
    let profile = load(dir.path()).unwrap();
    assert_eq!(
        profile.entry(Check::Lint).unwrap().argv,
        ["sh", "-c", "make lint"]
    );
}

#[test]
fn write_adds_checks_under_a_file_without_them() {
    let existing = "# config\nui:\n    dev_server: pnpm dev\n    url: http://localhost:5173\n";
    let dir = repo(&[("package.json", PKG), (OVERRIDE_FILE, existing)]);

    write(
        dir.path(),
        &[lint(vec![evidence("package.json", 3, r#""eslint""#)])],
    )
    .unwrap();

    assert_eq!(
        read(dir.path()),
        "# config\nchecks:\n  lint:\n    run: [pnpm, exec, eslint, .]\n    paths: true\nui:\n    dev_server: pnpm dev\n    url: http://localhost:5173\n"
    );
}

#[test]
fn write_fills_an_empty_checks_key_and_follows_its_indent() {
    let dir = repo(&[("package.json", PKG), (OVERRIDE_FILE, "checks:\n")]);
    write(
        dir.path(),
        &[lint(vec![evidence("package.json", 3, r#""eslint""#)])],
    )
    .unwrap();
    assert_eq!(
        read(dir.path()),
        "checks:\n  lint:\n    run: [pnpm, exec, eslint, .]\n    paths: true\n"
    );

    let dir = repo(&[
        ("package.json", PKG),
        (
            OVERRIDE_FILE,
            "checks:\n    test:\n        skip: true\n\n# end\n",
        ),
    ]);
    write(
        dir.path(),
        &[lint(vec![evidence("package.json", 3, r#""eslint""#)])],
    )
    .unwrap();
    assert_eq!(
        read(dir.path()),
        "checks:\n    test:\n        skip: true\n    lint:\n        run: [pnpm, exec, eslint, .]\n        paths: true\n\n# end\n"
    );
}

#[test]
fn write_leaves_an_invalid_verify_yaml_alone() {
    for broken in [
        "checks: [not, a, map]\n",
        "- a list\n",
        "checks: {lint: {skip: true}}\n",
        "checks:\n  lint:\n    run: [\n",
    ] {
        let dir = repo(&[("package.json", PKG), (OVERRIDE_FILE, broken)]);

        let result = write(
            dir.path(),
            &[Proposal {
                check: "types".into(),
                ..lint(vec![evidence("package.json", 3, r#""eslint""#)])
            }],
        );

        assert!(result.is_err(), "{broken:?}");
        assert_eq!(read(dir.path()), broken);
    }
}

#[test]
fn write_without_new_checks_leaves_the_file_alone() {
    let existing = "checks:\n  lint:\n    skip: true\n";
    let dir = repo(&[("package.json", PKG), (OVERRIDE_FILE, existing)]);

    let (written, notes) = write(
        dir.path(),
        &[lint(vec![evidence("package.json", 3, r#""eslint""#)])],
    )
    .unwrap();

    assert!(written.is_empty());
    assert_eq!(notes.len(), 1);
    assert_eq!(read(dir.path()), existing);
}
