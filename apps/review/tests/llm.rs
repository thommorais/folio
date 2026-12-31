use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use std::time::Duration;

use folio_review::llm::{
    Backend, Budget, Call, Claim, Claude, DEFAULT_MODEL, DiscoverRequest, MAX_DIFF, SCHEMA_VERSION,
    ValidateRequest,
};
use tempfile::TempDir;

const FOUND: &str = r#"{"category":"correctness","severity":"high","claim":"A divides by n without a check","trigger":"A(0)","impact":"panic","location":{"file":"a.go","symbol":"A","line":3},"citations":[{"file":"a.go","line":3,"text":"return 10 / n"}]}"#;

fn fake(reply: &str) -> (Claude, Rc<RefCell<Option<Call>>>) {
    let got = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&got);
    let reply = reply.to_string();
    let claude = Claude::with_runner(Box::new(move |call: &Call| {
        *seen.borrow_mut() = Some(call.clone());
        Ok(reply.clone().into_bytes())
    }));
    (claude, got)
}

fn copy_dir() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("a.go"),
        "package a\n\nfunc A(n int) int { return 10 / n }\n",
    )
    .unwrap();
    dir
}

fn findings_reply(items: &[&str]) -> String {
    format!(
        r#"{{"is_error":false,"structured_output":{{"findings":[{}]}}}}"#,
        items.join(",")
    )
}

#[test]
fn discover_runs_claude_read_only_in_the_copy() {
    let dir = copy_dir();
    let (mut claude, got) = fake(&findings_reply(&[FOUND]));

    let (findings, run) = claude
        .discover(&DiscoverRequest {
            dir: dir.path().to_path_buf(),
            goal: "add A".into(),
            snapshot: "snap_1".into(),
            diff: "+func A".into(),
            verification: r#"{"failed":false}"#.into(),
            untracked: vec!["new_test.go".into()],
            excluded: vec![".env".into()],
            ..DiscoverRequest::default()
        })
        .unwrap();

    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].claim, "A divides by n without a check");
    assert_eq!(findings[0].citations.len(), 1);
    assert_eq!(run.model, DEFAULT_MODEL);
    assert!(run.prompt.starts_with("sha256:"));
    assert_eq!(run.schema, SCHEMA_VERSION);
    let call = got.borrow().clone().unwrap();
    let argv = call.argv.join(" ");
    for want in [
        "claude -p",
        "--tools Read,Glob,Grep",
        "--json-schema ",
        "--permission-mode dontAsk",
        "--no-session-persistence",
        "--max-budget-usd ",
        "--system-prompt ",
    ] {
        assert!(argv.contains(want), "argv missing {want:?}: {argv}");
    }
    assert_eq!(call.dir, dir.path());
    assert_eq!(call.timeout, Duration::from_secs(900));
    for flag in ["FOLIO_REVIEW_INNER", "FOLIO_VERIFY_INNER"] {
        assert!(
            call.env.iter().any(|(k, v)| k == flag && v == "1"),
            "{flag} is not set"
        );
    }
    for want in [
        "add A",
        "snap_1",
        "+func A",
        r#"{"failed":false}"#,
        "new_test.go",
        ".env",
    ] {
        assert!(
            call.stdin.contains(want),
            "prompt missing {want:?}:\n{}",
            call.stdin
        );
    }
}

#[test]
fn discover_keeps_only_citations_found_in_the_copy() {
    let reply = FOUND.replacen(
        r#""citations":[{"file":"a.go","line":3,"text":"return 10 / n"}]"#,
        r#""citations":[{"file":"a.go","line":3,"text":"return 10 / n"},{"file":"a.go","line":3,"text":"return 10 / m"},{"file":"../a.go","line":1,"text":"package a"},{"file":"b.go","line":1,"text":"package a"}]"#,
        1,
    );
    let dir = copy_dir();
    let (mut claude, _) = fake(&findings_reply(&[&reply]));

    let (findings, _) = claude
        .discover(&DiscoverRequest {
            dir: dir.path().to_path_buf(),
            ..DiscoverRequest::default()
        })
        .unwrap();

    assert_eq!(findings.len(), 1);
    let citations = &findings[0].citations;
    assert_eq!(citations.len(), 1, "{citations:?}");
    assert_eq!(citations[0].text, "return 10 / n");
}

#[test]
fn discover_drops_a_finding_without_a_claim_trigger_impact_or_local_file() {
    let blank = FOUND.replacen(r#""trigger":"A(0)""#, r#""trigger":" ""#, 1);
    let outside = FOUND.replacen(
        r#""file":"a.go","symbol""#,
        r#""file":"../a.go","symbol""#,
        1,
    );
    let dir = copy_dir();
    let (mut claude, _) = fake(&findings_reply(&[FOUND, &blank, &outside]));

    let (findings, _) = claude
        .discover(&DiscoverRequest {
            dir: dir.path().to_path_buf(),
            ..DiscoverRequest::default()
        })
        .unwrap();

    assert_eq!(findings.len(), 1);
}

#[test]
fn discover_cuts_a_long_diff() {
    let dir = copy_dir();
    let (mut claude, got) = fake(&findings_reply(&[]));

    claude
        .discover(&DiscoverRequest {
            dir: dir.path().to_path_buf(),
            diff: "q".repeat(MAX_DIFF + 500),
            ..DiscoverRequest::default()
        })
        .unwrap();

    let stdin = got.borrow().clone().unwrap().stdin;
    assert!(stdin.matches('q').count() <= MAX_DIFF);
    assert!(stdin.contains("cut"));
}

#[test]
fn discover_returns_a_claude_error() {
    let dir = copy_dir();
    let (mut claude, _) = fake(r#"{"is_error":true,"subtype":"error_max_budget_usd"}"#);

    let err = claude
        .discover(&DiscoverRequest {
            dir: dir.path().to_path_buf(),
            ..DiscoverRequest::default()
        })
        .unwrap_err();

    assert!(err.to_string().contains("error_max_budget_usd"), "{err}");
}

#[test]
fn discover_refuses_a_reply_without_structured_output() {
    let dir = copy_dir();
    let (mut claude, _) = fake(r#"{"is_error":false,"structured_output":null}"#);

    let err = claude
        .discover(&DiscoverRequest {
            dir: dir.path().to_path_buf(),
            ..DiscoverRequest::default()
        })
        .unwrap_err();

    assert!(err.to_string().contains("no structured output"), "{err}");
}

#[test]
fn validate_sends_both_sets_and_keeps_only_known_verdicts() {
    let dir = copy_dir();
    let (mut claude, got) = fake(
        r#"{"is_error":false,"structured_output":{"verdicts":[
        {"finding":"f1","stance":"disputed","rationale":"n is never 0","citations":[{"file":"a.go","line":3,"text":"return 10 / n"}]},
        {"finding":"f1","stance":"confirmed","rationale":"again","citations":[]},
        {"finding":"f9","stance":"confirmed","rationale":"x","citations":[]},
        {"finding":"f2","stance":"maybe","rationale":"x","citations":[]}]}}"#,
    );
    let claim = |id: &str, text: &str| Claim {
        id: id.into(),
        claim: text.into(),
        file: "a.go".into(),
        ..Claim::default()
    };
    let theirs = vec![
        Claim {
            trigger: "A(0)".into(),
            impact: "panic".into(),
            line: 3,
            ..claim("f1", "A panics on zero")
        },
        claim("f2", "c2"),
    ];

    let (verdicts, run) = claude
        .validate(&ValidateRequest {
            dir: dir.path().to_path_buf(),
            goal: "add A".into(),
            findings: theirs,
            own: vec![claim("b_1", "B saw a missing test")],
            ..ValidateRequest::default()
        })
        .unwrap();

    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0].finding, "f1");
    assert_eq!(verdicts[0].stance, "disputed");
    assert_eq!(verdicts[0].citations.len(), 1);
    assert_eq!(run.schema, SCHEMA_VERSION);
    assert!(run.prompt.starts_with("sha256:"));
    let call = got.borrow().clone().unwrap();
    for want in ["A panics on zero", "B saw a missing test", "add A"] {
        assert!(
            call.stdin.contains(want),
            "prompt missing {want:?}:\n{}",
            call.stdin
        );
    }
    assert_eq!(call.dir, dir.path());
    assert_eq!(call.timeout, Duration::from_secs(600));
    assert!(call.argv.join(" ").contains("--tools Read,Glob,Grep"));
}

fn budget_arg(call: &Call) -> String {
    let at = call
        .argv
        .iter()
        .position(|arg| arg == "--max-budget-usd")
        .unwrap();
    call.argv[at + 1].clone()
}

#[test]
fn each_stage_has_a_default_budget_that_a_request_can_replace() {
    let dir = copy_dir();
    for (budget, discover, validate) in [(None, "1.00", "0.50"), (Some("2.5"), "2.50", "2.50")] {
        let budget = budget.map(|text| text.parse::<Budget>().unwrap());

        let (mut claude, got) = fake(&findings_reply(&[]));
        claude
            .discover(&DiscoverRequest {
                dir: dir.path().to_path_buf(),
                budget,
                ..DiscoverRequest::default()
            })
            .unwrap();
        assert_eq!(budget_arg(got.borrow().as_ref().unwrap()), discover);

        let (mut claude, got) = fake(r#"{"is_error":false,"structured_output":{"verdicts":[]}}"#);
        claude
            .validate(&ValidateRequest {
                dir: dir.path().to_path_buf(),
                budget,
                ..ValidateRequest::default()
            })
            .unwrap();
        assert_eq!(budget_arg(got.borrow().as_ref().unwrap()), validate);
    }
}

#[test]
fn a_budget_is_more_than_zero_and_at_most_the_cap() {
    for (text, want) in [("0.01", "0.01"), ("3", "3.00"), ("5.50", "5.50")] {
        assert_eq!(text.parse::<Budget>().unwrap().to_string(), want);
    }
    for text in [
        "0", "0.001", "-1", "5.501", "5.51", "NaN", "inf", "much", "",
    ] {
        let err = text.parse::<Budget>().unwrap_err();
        assert!(err.contains("5.50"), "{text}: {err}");
    }
}

#[test]
fn a_spent_budget_names_the_limit_and_the_flag() {
    let dir = copy_dir();
    let (mut claude, _) = fake(r#"{"is_error":true,"subtype":"error_max_budget_usd"}"#);

    let err = claude
        .validate(&ValidateRequest {
            dir: dir.path().to_path_buf(),
            ..ValidateRequest::default()
        })
        .unwrap_err()
        .to_string();

    for want in ["error_max_budget_usd", "$0.50", "--budget", "5.50"] {
        assert!(err.contains(want), "{want} not in {err}");
    }
}
