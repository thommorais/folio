use std::fs;
use std::path::Path;

use folio_verify::fallow::{self, Commentary, MAX_FINDINGS};
use serde_json::{Value, json};

fn changed(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| file.to_string()).collect()
}

fn parse(value: Value) -> Result<Commentary, String> {
    fallow::parse(value.to_string().as_bytes())
}

fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, body) in files {
        fs::write(dir.path().join(name), body).unwrap();
    }
    dir
}

fn applies(dir: &Path, files: &[&str]) -> bool {
    fallow::applies(dir, &changed(files))
}

#[test]
fn applies_only_when_the_repo_declares_fallow() {
    let config = repo(&[(".fallowrc.json", "{}")]);
    let dependency = repo(&[("package.json", r#"{"devDependencies":{"fallow":"3.37.0"}}"#)]);
    let neither = repo(&[("package.json", r#"{"devDependencies":{"oxlint":"1"}}"#)]);

    assert!(applies(config.path(), &["src/a.ts"]));
    assert!(applies(dependency.path(), &["src/a.ts"]));
    assert!(!applies(neither.path(), &["src/a.ts"]));
}

#[test]
fn applies_only_when_a_file_it_reads_changed() {
    let dir = repo(&[(".fallowrc.json", "{}")]);

    for file in ["a.tsx", "a.mjs", "a.css", "apps/web/package.json"] {
        assert!(applies(dir.path(), &["README.md", file]), "{file}");
    }
    assert!(!applies(
        dir.path(),
        &["src/main.rs", "README.md", "a.json"]
    ));
    assert!(!applies(dir.path(), &[]));
}

#[test]
fn findings_name_the_place_the_kind_and_the_subject() {
    let commentary = parse(json!({
        "verdict": "fail",
        "dead_code": {
            "summary": {"total_issues": 4},
            "unused_files": [
                {"path": "src/z.ts", "finding_id": "dc1:unused-file:1", "introduced": true}
            ],
            "unused_exports": [
                {"path": "src/a.ts", "export_name": "zz", "line": 122,
                 "finding_id": "dc1:unused-export:2", "introduced": true}
            ],
            "unlisted_dependencies": [
                {"package_name": "left-pad", "imported_from": [{"path": "src/b.ts", "line": 2}],
                 "finding_id": "dc1:unlisted-dependency:3", "introduced": true}
            ],
            "circular_dependencies": [
                {"files": ["src/a.ts", "src/b.ts"], "line": 1,
                 "finding_id": "dc1:circular-dependency:4", "introduced": true}
            ],
            "workspace_diagnostics": [{"path": ".", "kind": "boundaries-not-configured"}]
        },
        "complexity": {"findings": [
            {"path": "src/a.ts", "name": "list", "line": 33, "cyclomatic": 19, "cognitive": 28,
             "crap": 97.0, "introduced": true}
        ]},
        "duplication": {"clone_groups": [
            {"instances": [
                {"file": "src/a.ts", "start_line": 6, "end_line": 23},
                {"file": "src/b.ts", "start_line": 8, "end_line": 25}
            ], "line_count": 18, "introduced": true}
        ]}
    }))
    .unwrap();

    assert_eq!(commentary.tool, "fallow");
    assert_eq!(commentary.verdict, "fail");
    let mut findings = commentary.findings;
    findings.sort();
    assert_eq!(
        findings,
        [
            "src/a.ts:1 circular-dependency: src/a.ts, src/b.ts",
            "src/a.ts:122 unused-export: zz",
            "src/a.ts:33 complexity: list (cyclomatic 19, cognitive 28, CRAP 97)",
            "src/a.ts:6 duplication: 18 lines, also at src/b.ts:8",
            "src/b.ts:2 unlisted-dependency: left-pad",
            "src/z.ts unused-file",
        ]
    );
}

#[test]
fn inherited_findings_are_left_out_and_worsened_ones_are_marked() {
    let commentary = parse(json!({
        "verdict": "warn",
        "dead_code": {"unused_exports": [
            {"path": "src/a.ts", "export_name": "old", "line": 1,
             "finding_id": "dc1:unused-export:1", "introduced": false}
        ]},
        "complexity": {"findings": [
            {"path": "src/a.ts", "name": "same", "line": 2, "cyclomatic": 21, "cognitive": 19,
             "introduced": false, "attribution": "inherited"},
            {"path": "src/a.ts", "name": "worse", "line": 3, "cyclomatic": 19, "cognitive": 28,
             "introduced": false, "attribution": "worsened"}
        ]}
    }))
    .unwrap();

    assert_eq!(
        commentary.findings,
        ["src/a.ts:3 complexity, worse than before: worse (cyclomatic 19, cognitive 28)"]
    );
}

#[test]
fn a_long_list_is_cut_and_counts_the_rest() {
    let exports: Vec<Value> = (0..MAX_FINDINGS + 5)
        .map(|n| {
            json!({"path": "src/a.ts", "export_name": format!("e{n}"), "line": n,
                   "finding_id": "dc1:unused-export:1", "introduced": true})
        })
        .collect();

    let commentary =
        parse(json!({"verdict": "fail", "dead_code": {"unused_exports": exports}})).unwrap();

    assert_eq!(commentary.findings.len(), MAX_FINDINGS);
    assert_eq!(commentary.omitted, 5);
}

#[test]
fn output_without_a_verdict_is_an_error() {
    assert_eq!(
        parse(json!({"error": true, "message": "bad base ref"})),
        Err("bad base ref".into())
    );
    assert!(parse(json!({})).is_err());
    assert!(fallow::parse(b"not json").is_err());
}
