use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use chrono::{Duration, TimeZone, Utc};
use folio_verify::report::{Measured, Report};
use folio_verify::runs::{MAX_ALL, MAX_FILE_RUNS, MAX_RUNS, Runs, SavedRun, VERSION, details};
use verify_events::{Check, Diagnostic, Status};

fn saved(id: &str, minute: i64, dir: &str) -> SavedRun {
    let at = Utc.with_ymd_and_hms(2026, 12, 31, 9, 0, 0).unwrap() + Duration::minutes(minute);
    SavedRun {
        version: VERSION,
        run_id: id.into(),
        started_at: at,
        finished_at: at,
        dir: dir.into(),
        report: Report::default(),
        target: Default::default(),
        files: None,
        tools: BTreeMap::new(),
        details: Vec::new(),
    }
}

#[test]
fn a_run_is_found_by_its_id_the_start_of_it_or_as_the_latest_of_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path().join("runs"));
    let a = Path::new("/a");
    assert!(runs.list(a).unwrap().is_empty());
    for run in [
        saved("aaaa1111", 1, "/a"),
        saved("aaaa2222", 3, "/a"),
        saved("bbbb1111", 5, "/b"),
    ] {
        runs.save(&run).unwrap();
    }

    let id = |reference: &str| runs.find(a, reference).map(|run| run.run_id);

    assert_eq!(id("latest").unwrap(), "aaaa2222");
    assert_eq!(id("aaaa1111").unwrap(), "aaaa1111");
    assert_eq!(id("aaaa1").unwrap(), "aaaa1111");
    assert_eq!(id("bbbb").unwrap(), "bbbb1111");
    for (reference, want) in [
        ("aaaa", "more than one"),
        ("cccc", "no saved run"),
        ("a", "at least 4"),
    ] {
        let err = id(reference).unwrap_err().to_string();
        assert!(err.contains(want), "{reference}: {err}");
    }
    assert!(runs.find(Path::new("/c"), "latest").is_err());
    let listed: Vec<String> = runs
        .list(a)
        .unwrap()
        .into_iter()
        .map(|run| run.run_id)
        .collect();
    assert_eq!(listed, ["aaaa2222", "aaaa1111"]);
}

fn one_file(status: Status, run: SavedRun) -> SavedRun {
    SavedRun {
        report: Report {
            measured: Measured {
                checks: vec![Check {
                    name: "test".into(),
                    status,
                    scope: "file".into(),
                    ..Check::default()
                }],
            },
            ..Report::default()
        },
        ..run
    }
}

fn ids(runs: &Runs, dir: &str) -> Vec<String> {
    let listed = runs.list(Path::new(dir)).unwrap();
    listed.into_iter().map(|run| run.run_id).collect()
}

#[test]
fn many_runs_of_one_folder_do_not_remove_the_runs_of_another() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path());
    runs.save(&saved("aaaa1111", 0, "/a")).unwrap();
    for i in 0..MAX_RUNS + 3 {
        runs.save(&saved(&format!("{i:08}"), i as i64 + 1, "/b"))
            .unwrap();
    }

    assert_eq!(ids(&runs, "/a"), ["aaaa1111"]);
    assert_eq!(ids(&runs, "/b").len(), MAX_RUNS);
    assert_eq!(
        runs.find(Path::new("/b"), "aaaa").unwrap().dir,
        Path::new("/a")
    );
}

#[test]
fn passed_runs_of_one_file_do_not_remove_the_other_runs() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path());
    let target = folio_verify::folio::Target {
        ticket: "a-ticket".into(),
        ..Default::default()
    };
    runs.save(&one_file(Status::Fail, saved("aaaa1111", 0, "/a")))
        .unwrap();
    runs.save(&SavedRun {
        target,
        ..one_file(Status::Pass, saved("aaaa2222", 1, "/a"))
    })
    .unwrap();
    runs.save(&saved("aaaa3333", 2, "/a")).unwrap();
    for i in 0..MAX_RUNS + 3 {
        let run = saved(&format!("{i:08}"), i as i64 + 3, "/a");
        runs.save(&one_file(Status::Pass, run)).unwrap();
    }

    let kept = ids(&runs, "/a");

    assert_eq!(kept.len(), MAX_FILE_RUNS + 3);
    assert_eq!(kept[0], format!("{:08}", MAX_RUNS + 2));
    assert_eq!(kept[MAX_FILE_RUNS..], ["aaaa3333", "aaaa2222", "aaaa1111"]);
}

#[test]
fn all_folders_together_have_a_limit() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path());
    runs.save(&saved("aaaa1111", 0, "/a")).unwrap();
    for i in 0..MAX_ALL {
        let name = format!("20270101T{i:012}-{i:08}.json");
        fs::write(folder.path().join(name), "{}").unwrap();
    }
    let late = saved("bbbb1111", 60 * 24 * 400, "/b");
    runs.save(&late).unwrap();

    assert!(ids(&runs, "/a").is_empty());
    assert_eq!(ids(&runs, "/b"), ["bbbb1111"]);
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), MAX_ALL);
    assert!(runs.find(Path::new("/b"), "00000000").is_err());
}

#[test]
fn a_run_saved_before_each_folder_had_its_own_limit_is_still_found() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path());
    fs::write(
        folder.path().join("20261231T080000000000-dddd1111.json"),
        serde_json::to_vec(&saved("dddd1111", -60, "/a")).unwrap(),
    )
    .unwrap();
    runs.save(&saved("aaaa1111", 1, "/a")).unwrap();

    assert_eq!(ids(&runs, "/a"), ["aaaa1111", "dddd1111"]);
    assert_eq!(
        runs.find(Path::new("/a"), "dddd").unwrap().run_id,
        "dddd1111"
    );
}

#[test]
fn only_the_user_can_read_a_saved_run() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("runs");
    Runs::new(&path).save(&saved("aaaa1111", 1, "/a")).unwrap();

    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let first = |path: &Path| fs::read_dir(path).unwrap().next().unwrap().unwrap().path();
    let own = first(&path);
    let file = first(&own);

    assert_eq!(
        (mode(&path), mode(&own), mode(&file)),
        (0o700, 0o700, 0o600)
    );
}

#[test]
fn the_oldest_runs_are_removed_and_other_files_stay() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path());
    fs::write(folder.path().join("notes.txt"), "keep").unwrap();
    for i in 0..MAX_RUNS + 3 {
        runs.save(&saved(&format!("{i:08}"), i as i64, "/a"))
            .unwrap();
    }

    let kept = runs.list(Path::new("/a")).unwrap();

    assert_eq!(kept.len(), MAX_RUNS);
    assert_eq!(kept.last().unwrap().run_id, "00000003");
    assert!(folder.path().join("notes.txt").exists());
}

#[test]
fn a_run_of_a_newer_version_or_a_broken_file_is_named_and_does_not_hide_the_others() {
    let folder = tempfile::tempdir().unwrap();
    let runs = Runs::new(folder.path());
    runs.save(&saved("aaaa1111", 1, "/a")).unwrap();
    fs::write(
        folder.path().join("20270101T000000-bbbb1111.json"),
        r#"{"version":99}"#,
    )
    .unwrap();
    fs::write(folder.path().join("20270101T000001-cccc1111.json"), "{").unwrap();
    let a = Path::new("/a");

    assert_eq!(runs.find(a, "latest").unwrap().run_id, "aaaa1111");
    assert!(
        runs.find(a, "bbbb1111")
            .unwrap_err()
            .to_string()
            .contains("newer")
    );
    assert!(
        runs.find(a, "cccc1111")
            .unwrap_err()
            .to_string()
            .contains("not readable")
    );
}

#[test]
fn a_failure_has_its_long_message_until_the_details_reach_their_limit() {
    let diagnostic = |id: &str, message: String| Diagnostic {
        id: id.into(),
        message,
        ..Diagnostic::default()
    };
    let long = "x".repeat(8000);
    let check = Check {
        name: "test".into(),
        status: Status::Fail,
        diagnostics: (0..200)
            .map(|i| diagnostic(&format!("d{i}"), "short".into()))
            .collect(),
        details: (0..200)
            .map(|i| diagnostic(&format!("d{i}"), long.clone()))
            .collect(),
        ..Check::default()
    };
    let run = SavedRun {
        details: details(std::slice::from_ref(&check)),
        report: Report {
            measured: Measured {
                checks: vec![check],
            },
            ..Report::default()
        },
        ..saved("aaaa1111", 1, "/a")
    };

    assert_eq!(run.failures("d0")[0].diagnostic.message, long);
    assert_eq!(run.failures("d199")[0].diagnostic.message, "short");
    assert!(run.failures("nope").is_empty());
}
