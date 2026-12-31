use std::fs;

use folio_verify::workspace::Workspace;
use tempfile::TempDir;

fn tree(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, body) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
    dir
}

fn monorepo() -> TempDir {
    tree(&[
        ("package.json", r#"{"name":"root"}"#),
        (
            "pnpm-workspace.yaml",
            "packages:\n  - 'apps/*'\n  - 'packages/*'\n  - '!packages/ignored'\n",
        ),
        ("packages/domain/package.json", r#"{"name":"@x/domain"}"#),
        (
            "packages/ui/package.json",
            r#"{"name":"@x/ui","dependencies":{"@x/domain":"workspace:*","react":"^19"}}"#,
        ),
        ("packages/core/package.json", r#"{"name":"@x/core"}"#),
        ("packages/core/go.mod", "module x/core\n"),
        ("packages/ignored/package.json", r#"{"name":"@x/ignored"}"#),
        (
            "apps/web/package.json",
            r#"{"name":"@x/web","devDependencies":{"@x/ui":"workspace:^"}}"#,
        ),
        ("apps/base/package.json", r#"{"name":"@x/base"}"#),
        (
            "apps/base/go.mod",
            "module x/base\n\nrequire x/core v0.0.0\n\nreplace x/core => ../../packages/core\n",
        ),
        ("apps/docs/README.md", "no manifest"),
        ("tools/script/Makefile", "test:\n\t@true\n"),
    ])
}

fn select(ws: &Workspace, changed: &[&str]) -> Vec<String> {
    ws.select(&files(changed))
        .into_iter()
        .map(|pick| pick.package)
        .collect()
}

fn files(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn members_come_from_pnpm_workspace_globs() {
    let root = monorepo();

    let ws = Workspace::load(root.path()).unwrap();

    assert_eq!(
        ws.dirs(),
        files(&[
            "apps/base",
            "apps/web",
            "packages/core",
            "packages/domain",
            "packages/ui"
        ])
    );
}

#[test]
fn members_come_from_package_json_workspaces() {
    for root in [
        r#"{"workspaces":["libs/*"]}"#,
        r#"{"workspaces":{"packages":["libs/*"]}}"#,
    ] {
        let dir = tree(&[
            ("package.json", root),
            ("libs/a/package.json", r#"{"name":"a"}"#),
        ]);

        let ws = Workspace::load(dir.path()).unwrap();

        assert_eq!(ws.dirs(), files(&["libs/a"]), "{root}");
    }
}

#[test]
fn a_double_star_pattern_takes_nested_members_and_skips_node_modules() {
    let dir = tree(&[
        ("pnpm-workspace.yaml", "packages:\n  - 'libs/**'\n"),
        ("libs/a/package.json", r#"{"name":"a"}"#),
        ("libs/group/b/package.json", r#"{"name":"b"}"#),
        ("libs/a/node_modules/c/package.json", r#"{"name":"c"}"#),
        ("libs/.hidden/package.json", r#"{"name":"h"}"#),
    ]);

    let ws = Workspace::load(dir.path()).unwrap();

    assert_eq!(ws.dirs(), files(&["libs/a", "libs/group/b"]));
}

#[test]
fn a_repo_without_workspaces_has_no_members() {
    let dir = tree(&[("package.json", r#"{"name":"solo"}"#)]);

    assert!(Workspace::load(dir.path()).unwrap().dirs().is_empty());
}

#[test]
fn an_invalid_pnpm_workspace_file_is_an_error() {
    let dir = tree(&[("pnpm-workspace.yaml", "packages: [\n")]);

    assert!(Workspace::load(dir.path()).is_err());
}

#[test]
fn select_takes_touched_members_and_their_dependents() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();

    let got = select(&ws, &["packages/domain/src/x.ts", "README.md"]);

    assert_eq!(got, files(&["apps/web", "packages/domain", "packages/ui"]));
}

#[test]
fn select_follows_local_go_replaces() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();

    assert_eq!(
        select(&ws, &["packages/core/store.go"]),
        files(&["apps/base", "packages/core"])
    );
}

#[test]
fn select_takes_the_nearest_manifest_outside_the_workspace() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();

    assert_eq!(
        select(&ws, &["tools/script/run.sh", "apps/docs/README.md"]),
        files(&["tools/script"])
    );
}

#[test]
fn select_ignores_root_files_that_no_package_shares() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();

    assert!(select(&ws, &["README.md", ".verify.yaml"]).is_empty());
}

#[test]
fn shared_root_files_select_every_member() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();

    for file in [
        "package.json",
        "pnpm-lock.yaml",
        "pnpm-workspace.yaml",
        "Cargo.lock",
        "nx.json",
        "tsconfig.base.json",
        "eslint.config.mjs",
        ".oxlintrc.json",
    ] {
        assert_eq!(select(&ws, &[file]), ws.dirs(), "{file}");
    }
    assert!(select(&ws, &["apps/docs/tsconfig.json"]).is_empty());
}

#[test]
fn a_removed_member_selects_every_member() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();

    assert_eq!(select(&ws, &["packages/gone/package.json"]), ws.dirs());
}

#[test]
fn each_pick_gives_its_reason() {
    let root = monorepo();
    let ws = Workspace::load(root.path()).unwrap();
    let reasons = |changed: &[&str]| -> Vec<(String, String)> {
        ws.select(&files(changed))
            .into_iter()
            .map(|pick| (pick.package, pick.reason))
            .collect()
    };
    let pair = |package: &str, reason: &str| (package.to_string(), reason.to_string());

    assert_eq!(
        reasons(&["packages/domain/src/x.ts"]),
        [
            pair("apps/web", "depends on packages/ui"),
            pair("packages/domain", "changed files"),
            pair("packages/ui", "depends on packages/domain"),
        ]
    );
    assert_eq!(
        reasons(&["pnpm-lock.yaml", "packages/domain/src/x.ts"])[0],
        pair("apps/base", "pnpm-lock.yaml changed")
    );
}
