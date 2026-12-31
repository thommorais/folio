use std::thread;
use std::time::{Duration, Instant};

use folio_verify::capture::MAX_CAPTURE;
use folio_verify::runner::{Cancel, Command, display, go_duration, run, trim};

fn command(argv: &[&str], timeout: Duration) -> (Command, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let command = Command {
        argv: argv.iter().map(|arg| arg.to_string()).collect(),
        dir: dir.path().to_path_buf(),
        timeout,
    };
    (command, dir)
}

#[test]
fn run_captures_the_exit_code_and_output() {
    let (c, _dir) = command(
        &["sh", "-c", "echo out; echo err >&2; exit 3"],
        Duration::from_secs(5),
    );

    let r = run(&c, &Cancel::default());

    assert_eq!(r.exit_code, 3);
    assert!(
        r.output.contains("out") && r.output.contains("err"),
        "{}",
        r.output
    );
    assert_eq!(r.command, r#"sh -c "echo out; echo err >&2; exit 3""#);
    assert!(r.duration > Duration::ZERO);
}

#[test]
fn run_passes_with_a_zero_exit() {
    let (c, _dir) = command(&["true"], Duration::from_secs(5));

    let r = run(&c, &Cancel::default());

    assert_eq!(r.exit_code, 0);
    assert!(!r.timed_out);
}

#[test]
fn run_reports_a_missing_tool_as_127() {
    let (c, _dir) = command(&["folio-verify-no-such-tool"], Duration::from_secs(5));

    let r = run(&c, &Cancel::default());

    assert_eq!(r.exit_code, 127);
    assert!(
        r.output.contains("folio-verify-no-such-tool"),
        "{}",
        r.output
    );
}

#[test]
fn run_kills_the_whole_process_group_on_timeout() {
    let (c, _dir) = command(
        &["sh", "-c", "sleep 30 & sleep 30; wait"],
        Duration::from_millis(200),
    );
    let start = Instant::now();

    let r = run(&c, &Cancel::default());

    assert!(r.timed_out);
    assert_eq!(r.exit_code, 124);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "a child kept the pipes open"
    );
    assert!(r.output.contains("timed out after 200ms"), "{}", r.output);
}

#[test]
fn run_stops_when_cancelled() {
    let (c, _dir) = command(
        &["sh", "-c", "sleep 30 & sleep 30; wait"],
        Duration::from_secs(30),
    );
    let cancel = Cancel::default();
    let trigger = cancel.clone();
    let start = Instant::now();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        trigger.cancel();
    });

    let r = run(&c, &cancel);

    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(!r.timed_out);
    assert_eq!(r.exit_code, -1);
    assert!(
        r.output.ends_with("the run was interrupted"),
        "{}",
        r.output
    );
}

#[test]
fn run_holds_a_limited_part_of_a_very_long_output() {
    let (c, _dir) = command(
        &[
            "sh",
            "-c",
            "echo first; head -c 40000000 /dev/zero | tr '\\0' x; echo; echo last; exit 1",
        ],
        Duration::from_secs(30),
    );

    let r = run(&c, &Cancel::default());

    assert_eq!(r.exit_code, 1);
    assert!(r.complete.starts_with("first\n") && r.complete.ends_with("\nlast\n"));
    assert!(r.complete.len() < MAX_CAPTURE + 100, "{}", r.complete.len());
    assert_eq!(r.left_out, 40_000_000 + 12 - MAX_CAPTURE);
}

#[test]
fn run_does_not_wait_for_a_child_that_holds_the_pipe() {
    let (c, _dir) = command(
        &["sh", "-c", "sleep 30 & echo done"],
        Duration::from_secs(30),
    );
    let start = Instant::now();

    let r = run(&c, &Cancel::default());

    assert_eq!(r.exit_code, 0);
    assert!(r.output.contains("done"), "{}", r.output);
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn display_quotes_arguments_like_go() {
    assert_eq!(display(&["make".into(), "test".into()]), "make test");
    assert_eq!(
        display(&["sh".into(), "-c".into(), "a \"b\"\n".into(), String::new()]),
        r#"sh -c "a \"b\"\n" """#
    );
}

#[test]
fn trim_keeps_the_tail() {
    let mut lines: Vec<String> = (0..300)
        .map(|i| {
            format!(
                "{} line {}",
                "x".repeat(10),
                (b'a' + (i % 26) as u8) as char
            )
        })
        .collect();
    lines.push("final error".into());

    let out = trim(&lines.join("\n"), 50, 1 << 20);

    assert!(out.starts_with("… 251 lines omitted\n"), "{}", &out[..40]);
    assert!(out.ends_with("final error"));
    assert_eq!(out.matches('\n').count(), 50);
}

#[test]
fn trim_caps_bytes_on_a_char_boundary() {
    let out = trim(&format!("{}\nend", "é".repeat(5000)), 100, 101);

    assert!(out.starts_with("… output cut to the last 101 bytes\n"));
    assert!(out.len() <= 101 + "… output cut to the last 101 bytes\n".len());
    assert!(out.ends_with("end"));
}

#[test]
fn trim_leaves_short_output_alone() {
    assert_eq!(trim("ok\n", 50, 1000), "ok");
}

#[test]
fn durations_print_like_go() {
    for (duration, want) in [
        (Duration::ZERO, "0s"),
        (Duration::from_millis(200), "200ms"),
        (Duration::from_micros(1500), "1.5ms"),
        (Duration::from_secs(90), "1m30s"),
        (Duration::from_secs(600), "10m0s"),
        (Duration::from_millis(3_723_500), "1h2m3.5s"),
    ] {
        assert_eq!(go_duration(duration), want);
    }
}
