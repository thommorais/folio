use std::time::{Duration, Instant};

use claude_runner::{Call, execute};

fn shell(script: &str, stdin: &str, timeout: Duration) -> Result<Vec<u8>, String> {
    execute(&Call {
        argv: ["sh", "-c", script].map(String::from).to_vec(),
        dir: std::env::temp_dir(),
        env: vec![("INNER".to_string(), "1".to_string())],
        stdin: stdin.to_string(),
        timeout,
    })
}

const LONG: Duration = Duration::from_secs(20);
const SHORT: Duration = Duration::from_millis(200);

#[test]
fn gives_the_prompt_and_the_environment_and_returns_the_output() {
    let out = shell("cat; printf \" $INNER\"", "hello", LONG).unwrap();

    assert_eq!(String::from_utf8(out).unwrap(), "hello 1");
}

#[test]
fn reports_a_failure_only_when_there_is_no_output() {
    let failed = shell("echo not logged in >&2; exit 3", "", LONG).unwrap_err();
    assert!(failed.contains("3"), "{failed}");
    assert!(failed.contains("not logged in"), "{failed}");

    assert_eq!(shell("printf {}; exit 1", "", LONG).unwrap(), b"{}");
}

#[test]
fn stops_at_the_timeout() {
    let start = Instant::now();

    let error = shell("exec sleep 5", "", SHORT).unwrap_err();

    assert_eq!(error, "no answer within 200ms");
    assert!(start.elapsed() < Duration::from_secs(3));
}

#[test]
fn stops_at_the_timeout_when_a_child_process_keeps_the_output_open() {
    let start = Instant::now();

    let error = shell("sleep 5 & sleep 5", "", SHORT).unwrap_err();

    assert_eq!(error, "no answer within 200ms");
    assert!(start.elapsed() < Duration::from_secs(3));
}

#[test]
fn stops_at_the_timeout_when_the_prompt_is_never_read() {
    let start = Instant::now();

    let error = shell("sleep 5 & sleep 5", &"x".repeat(1_000_000), SHORT).unwrap_err();

    assert_eq!(error, "no answer within 200ms");
    assert!(start.elapsed() < Duration::from_secs(3));
}

#[test]
fn stops_at_the_timeout_when_only_a_child_process_is_left() {
    let start = Instant::now();

    let error = shell("sleep 5 &", "", SHORT).unwrap_err();

    assert_eq!(error, "no answer within 200ms");
    assert!(start.elapsed() < Duration::from_secs(3));
}
