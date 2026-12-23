use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use folio_verify::llm::{
    Backend, Call, Claude, Evidence, ExcerptRequest, JudgeRequest, MAX_LINES, ProposeRequest,
};

const OUTPUT: &str =
    "src/a.ts:3:1 error x is never used\nsrc/b.ts:9:2 error y is never used\n2 problems";

fn fake(reply: Result<&str, &str>) -> (Claude, Arc<Mutex<Option<Call>>>) {
    let seen = Arc::new(Mutex::new(None));
    let record = Arc::clone(&seen);
    let reply = reply.map(String::from).map_err(String::from);
    let claude = Claude::with_runner(
        "/repo",
        Box::new(move |call: &Call| {
            *record.lock().unwrap() = Some(call.clone());
            reply.clone().map(String::into_bytes)
        }),
    );
    (claude, seen)
}

fn seen(call: &Arc<Mutex<Option<Call>>>) -> Call {
    call.lock().unwrap().clone().expect("claude was not called")
}

fn excerpt_request(check: &str, command: &str) -> ExcerptRequest {
    ExcerptRequest {
        check: check.into(),
        command: command.into(),
        output: OUTPUT.into(),
    }
}

#[test]
fn excerpt_calls_claude_headless_with_the_users_login() {
    let (claude, call) = fake(Ok(
        r#"{"type":"result","subtype":"success","is_error":false,"structured_output":{"summary":"Two variables are never used.","lines":["src/a.ts:3:1 error x is never used"]}}"#,
    ));

    let excerpt = claude
        .excerpt(&excerpt_request("lint", "pnpm run lint"))
        .unwrap();

    assert_eq!(excerpt.summary, "Two variables are never used.");
    assert_eq!(excerpt.lines, ["src/a.ts:3:1 error x is never used"]);
    let call = seen(&call);
    let argv = call.argv.join(" ");
    for want in [
        "claude -p",
        "--model claude-sonnet-5-5",
        "--output-format json",
        "--json-schema ",
        "--tools  ",
        "--permission-mode dontAsk",
        "--no-session-persistence",
        "--max-budget-usd 0.25",
        "--system-prompt ",
    ] {
        assert!(argv.contains(want), "argv missing {want:?}: {argv}");
    }
    assert!(!call.argv.iter().any(|arg| arg == "--bare"));
    assert_eq!(call.dir, PathBuf::from("/repo"));
    assert!(
        call.env
            .contains(&("FOLIO_VERIFY_INNER".into(), "1".into()))
    );
    assert_eq!(call.timeout, Duration::from_secs(120));
    for want in ["Check: lint", "Command: pnpm run lint", OUTPUT] {
        assert!(
            call.stdin.contains(want),
            "prompt missing {want:?}:\n{}",
            call.stdin
        );
    }
}

#[test]
fn excerpt_keeps_only_verbatim_lines() {
    let (claude, _) = fake(Ok(
        r#"{"is_error":false,"structured_output":{"summary":"x","lines":["src/a.ts:3:1 error x is never used","src/a.ts:3 x unused","","  src/b.ts:9:2 error y is never used  "]}}"#,
    ));

    let excerpt = claude.excerpt(&excerpt_request("lint", "")).unwrap();

    assert_eq!(
        excerpt.lines,
        [
            "src/a.ts:3:1 error x is never used",
            "src/b.ts:9:2 error y is never used"
        ]
    );
}

#[test]
fn excerpt_caps_lines() {
    let lines = vec![r#""2 problems""#; 30].join(",");
    let reply =
        format!(r#"{{"is_error":false,"structured_output":{{"summary":"x","lines":[{lines}]}}}}"#);
    let (claude, _) = fake(Ok(&reply));

    let excerpt = claude.excerpt(&excerpt_request("", "")).unwrap();

    assert_eq!(excerpt.lines.len(), MAX_LINES);
}

#[test]
fn excerpt_errors() {
    for (reply, want) in [
        (
            Err("No such file or directory (os error 2)"),
            "claude: No such file",
        ),
        (
            Ok(r#"{"is_error":true,"subtype":"error_max_budget_usd","result":"budget"}"#),
            "claude returned an error: error_max_budget_usd",
        ),
        (
            Ok(r#"{"is_error":false,"result":"plain text"}"#),
            "claude returned no structured output",
        ),
        (
            Ok(r#"{"is_error":false,"structured_output":null}"#),
            "claude returned no structured output",
        ),
        (Ok("oops"), "claude: "),
        (
            Ok(r#"{"is_error":false,"structured_output":{"summary":"  ","lines":[]}}"#),
            "claude returned an empty summary",
        ),
    ] {
        let (claude, _) = fake(reply);
        let err = claude
            .excerpt(&excerpt_request("", ""))
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{reply:?}: err {err:?}, want {want:?}");
    }
}

#[test]
fn propose_reads_the_repo_with_read_only_tools() {
    let (claude, call) = fake(Ok(
        r#"{"is_error":false,"structured_output":{"proposals":[{"check":"lint","run":["pnpm","exec","eslint","."],"paths":true,"reason":"The repo uses eslint.","evidence":[{"file":"package.json","line":3,"text":"\"eslint\": \"^9.0.0\""}]}]}}"#,
    ));

    let proposals = claude
        .propose(&ProposeRequest {
            checks: vec!["lint".into(), "types".into()],
            stacks: vec!["node".into()],
        })
        .unwrap();

    assert_eq!(proposals.len(), 1);
    let p = &proposals[0];
    assert_eq!(p.check, "lint");
    assert_eq!(p.run, ["pnpm", "exec", "eslint", "."]);
    assert!(p.paths);
    assert_eq!(p.reason, "The repo uses eslint.");
    assert_eq!(
        p.evidence,
        [Evidence {
            file: "package.json".into(),
            line: 3,
            text: r#""eslint": "^9.0.0""#.into()
        }]
    );
    let call = seen(&call);
    let argv = call.argv.join(" ");
    assert!(argv.contains("--tools Read,Glob,Grep"), "{argv}");
    assert!(argv.contains("--max-budget-usd 0.50"), "{argv}");
    assert_eq!(call.timeout, Duration::from_secs(300));
    for want in ["Checks: lint, types", "Stacks: node"] {
        assert!(
            call.stdin.contains(want),
            "prompt missing {want:?}:\n{}",
            call.stdin
        );
    }
}

#[test]
fn propose_returns_the_claude_error() {
    let (claude, _) = fake(Ok(r#"{"is_error":true,"subtype":"error_max_budget_usd"}"#));

    let err = claude
        .propose(&ProposeRequest {
            checks: vec!["lint".into()],
            stacks: Vec::new(),
        })
        .unwrap_err();

    assert!(err.to_string().contains("error_max_budget_usd"));
}

#[test]
fn judge_reads_the_screenshot_against_the_goal() {
    let (claude, call) = fake(Ok(
        r#"{"is_error":false,"structured_output":{"verdict":"The page shows a login form with email and password fields."}}"#,
    ));

    let verdict = claude
        .judge(&JudgeRequest {
            goal: "add a login form".into(),
            url: "http://localhost:5173/".into(),
            screenshot: "/cache/shots/a.png".into(),
        })
        .unwrap();

    assert_eq!(
        verdict,
        "The page shows a login form with email and password fields."
    );
    let call = seen(&call);
    let argv = call.argv.join(" ");
    assert!(argv.contains("--tools Read "), "{argv}");
    assert!(argv.ends_with("--add-dir /cache/shots"), "{argv}");
    for want in [
        "Goal: add a login form",
        "URL: http://localhost:5173/",
        "Screenshot: /cache/shots/a.png",
    ] {
        assert!(
            call.stdin.contains(want),
            "prompt missing {want:?}:\n{}",
            call.stdin
        );
    }
}

#[test]
fn judge_refuses_an_empty_verdict() {
    let (claude, _) = fake(Ok(
        r#"{"is_error":false,"structured_output":{"verdict":"  "}}"#,
    ));

    let result = claude.judge(&JudgeRequest {
        goal: "g".into(),
        url: String::new(),
        screenshot: "/s.png".into(),
    });

    assert!(result.is_err());
}
