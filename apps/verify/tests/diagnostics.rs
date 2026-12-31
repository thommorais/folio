use std::fs;
use std::path::Path;

use folio_verify::diagnostics::{Extraction, MAX_BYTES, extract};
use verify_events::Diagnostic;

fn sample(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/diagnostics")
            .join(format!("{name}.txt")),
    )
    .unwrap()
}

fn places(found: &Extraction) -> Vec<(&str, &str, u32, u32)> {
    found
        .diagnostics
        .iter()
        .map(|d| (d.name.as_str(), d.file.as_str(), d.line, d.column))
        .collect()
}

fn only<'a>(found: &'a Extraction, name: &str) -> &'a Diagnostic {
    let same: Vec<_> = found
        .diagnostics
        .iter()
        .filter(|d| d.name == name)
        .collect();
    assert_eq!(same.len(), 1, "{name}: {found:#?}");
    same[0]
}

#[test]
fn cargo_test_gives_each_failed_test_its_assertion() {
    let found = extract(&sample("cargo-test"));

    assert_eq!(
        places(&found),
        [
            ("tests::eq", "src/lib.rs", 6, 34),
            ("tests::result", "", 0, 0)
        ]
    );
    let eq = only(&found, "tests::eq");
    assert_eq!(eq.parser, "cargo-test");
    assert_eq!(
        eq.message,
        "assertion `left == right` failed: sum\n\nof things\n  left: 1\n right: 2"
    );
    assert_eq!(
        only(&found, "tests::result").message,
        "Error: \"bad result\""
    );
    assert_eq!(found.note, "");
}

#[test]
fn a_failed_cargo_test_without_a_block_keeps_its_name() {
    let found = extract("test a::b ... FAILED\ntest c ... ok\n");

    assert_eq!(places(&found), [("a::b", "", 0, 0)]);
}

#[test]
fn rustc_errors_have_a_code_and_a_place() {
    let found = extract(&sample("clippy"));

    assert_eq!(places(&found), [("E0308", "src/lib.rs", 2, 21)]);
    assert!(
        found.diagnostics[0]
            .message
            .starts_with("mismatched types\n")
    );
    assert!(found.diagnostics[0].message.contains("expected `i32`"));
}

#[test]
fn clippy_errors_have_their_lint() {
    let found = extract(
        "error: unneeded `return` statement\n --> src/lib.rs:1:27\n  |\n1 | pub fn f(x: i32) -> i32 { return x; }\n  |                           ^^^^^^^^\n  |\n  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#needless_return\n  = note: `-D clippy::needless-return` implied by `-D warnings`\n\n",
    );

    assert_eq!(
        places(&found),
        [("clippy::needless-return", "src/lib.rs", 1, 27)]
    );
}

#[test]
fn go_test_gives_subtests_and_panics() {
    let found = extract(&sample("go-test"));

    assert_eq!(
        places(&found),
        [
            ("TestA/sub", "x_test.go", 3, 0),
            ("TestB", "x_test.go", 4, 0),
            ("TestZ", "/repo/x_test.go", 5, 0)
        ]
    );
    assert_eq!(only(&found, "TestA/sub").message, "got 1\n    want 2");
    assert!(
        only(&found, "TestZ")
            .message
            .starts_with("panic: assignment to entry in nil map")
    );
}

#[test]
fn go_build_and_lint_lines_have_a_place() {
    let found = extract(
        "# x/bad\nvet: bad/b.go:2:25: cannot use \"x\" as int value\nmain.go:9:2: Error return value is not checked (errcheck)\n",
    );

    assert_eq!(
        places(&found),
        [("", "bad/b.go", 2, 25), ("errcheck", "main.go", 9, 2)]
    );
}

#[test]
fn tsc_plain_and_pretty_give_the_same_diagnostics() {
    let plain = extract(&sample("tsc"));
    let pretty = extract(&sample("tsc-pretty"));

    let want = [("TS2322", "t.ts", 1, 7), ("TS2322", "t.ts", 2, 28)];
    assert_eq!(places(&plain), want);
    assert_eq!(places(&pretty), want);
    let ids = |found: &Extraction| -> Vec<String> {
        found.diagnostics.iter().map(|d| d.id.clone()).collect()
    };
    assert_eq!(ids(&plain), ids(&pretty));
}

#[test]
fn vitest_gives_the_test_the_diff_and_the_place() {
    let found = extract(&sample("vitest"));

    assert_eq!(
        places(&found),
        [
            ("", "b.test.ts", 1, 1),
            ("sum > adds", "a.test.ts", 3, 50),
            ("throws", "a.test.ts", 5, 30)
        ]
    );
    let adds = only(&found, "sum > adds");
    assert!(adds.message.contains("-     3,\n+     2,"), "{adds:?}");
    assert!(!adds.message.contains("describe('sum'"), "{adds:?}");
}

#[test]
fn jest_gives_the_test_and_the_place() {
    let found = extract(&sample("jest"));

    assert_eq!(places(&found), [("sum › adds", "src/sum.test.js", 4, 23)]);
    assert!(
        found.diagnostics[0]
            .message
            .contains("Expected: 3\nReceived: 2")
    );
}

#[test]
fn linters_give_the_rule_and_leave_out_warnings() {
    let oxlint = extract(&sample("oxlint"));
    let eslint = extract(&sample("eslint"));
    let graphical = extract(
        "\n  × eslint(no-debugger): `debugger` statement is not allowed\n   ╭─[src/t.ts:3:1]\n 2 │ x\n 3 │ debugger\n   ╰────\n",
    );

    assert_eq!(oxlint.diagnostics.len(), 11);
    assert_eq!(places(&oxlint)[0], ("eslint(no-unused-vars)", "t.ts", 1, 7));
    assert_eq!(
        places(&eslint),
        [("no-unused-vars", "/repo/src/a.js", 1, 10)]
    );
    assert_eq!(
        places(&graphical),
        [("eslint(no-debugger)", "src/t.ts", 3, 1)]
    );
}

#[test]
fn a_failure_survives_noise_wherever_it_is() {
    let noise = |n: usize| -> String {
        (0..n)
            .map(|i| format!("info: request {i} served in 3ms\n"))
            .collect()
    };
    for failure in [
        sample("cargo-test"),
        sample("vitest"),
        "AssertionError: expected 3 to be 4\n".into(),
    ] {
        let alone = extract(&failure).diagnostics;
        assert!(!alone.is_empty());
        for (before, after) in [(0, 2000), (1000, 1000), (2000, 0)] {
            let found = extract(&format!("{}{failure}{}", noise(before), noise(after)));
            let ids =
                |all: &[Diagnostic]| -> Vec<String> { all.iter().map(|d| d.id.clone()).collect() };
            assert_eq!(ids(&found.diagnostics), ids(&alone), "{before} {after}");
            assert_eq!(
                found.diagnostics[0].output_line,
                alone[0].output_line + before as u32
            );
        }
    }
}

#[test]
fn an_unknown_tool_falls_back_to_lines_that_look_like_errors() {
    let found = extract(
        "checking 3 files\nall good, 0 errors\nFATAL: schema is stale\n  run the migration\ndone\n",
    );

    assert_eq!(found.diagnostics.len(), 1);
    assert_eq!(found.diagnostics[0].parser, "fallback");
    assert_eq!(
        found.diagnostics[0].message,
        "FATAL: schema is stale\n  run the migration"
    );
    assert_eq!(found.diagnostics[0].output_line, 3);
    assert!(found.note.contains("no known format"), "{}", found.note);
}

#[test]
fn output_without_a_failure_line_says_so() {
    let found = extract("one\ntwo\n");

    assert!(found.diagnostics.is_empty());
    assert!(
        found.note.contains("no line looks like a failure"),
        "{}",
        found.note
    );
}

#[test]
fn the_same_diagnostic_is_counted_and_other_places_stay() {
    let error = |line| format!("a.ts({line},1): error TS1: bad\n");
    let found = extract(&format!("{}{}{}", error(1), error(1), error(2)));

    let counts: Vec<(u32, u32)> = found
        .diagnostics
        .iter()
        .map(|d| (d.line, d.count))
        .collect();
    assert_eq!(counts, [(1, 2), (2, 1)]);
    assert_ne!(found.diagnostics[0].id, found.diagnostics[1].id);
}

#[test]
fn an_id_does_not_change_when_only_the_line_moves() {
    let id = |line| {
        extract(&format!("a.ts({line},1): error TS1: bad\n")).diagnostics[0]
            .id
            .clone()
    };

    assert_eq!(id(1), id(40));
}

#[test]
fn many_failures_keep_every_name_and_long_ones_are_cut() {
    let long = "x".repeat(200);
    let blocks: String = (0..60)
        .map(|i| {
            format!(
                "---- t{i} stdout ----\n{}\n",
                format!("{long}\n").repeat(30)
            )
        })
        .collect();

    let found = extract(&blocks);

    assert_eq!(found.diagnostics.len(), 60);
    let size: usize = found.diagnostics.iter().map(|d| d.message.len()).sum();
    assert!(size <= MAX_BYTES, "{size}");
    assert!(found.diagnostics[0].message.contains("lines cut"));
    assert!(found.note.contains("shortened"), "{}", found.note);
}

#[test]
fn diagnostics_over_the_limit_are_counted() {
    let errors: String = (1..=500)
        .map(|line| format!("a.ts({line},1): error TS1: bad {line}\n"))
        .collect();

    let found = extract(&errors);

    let left_out = 500 - found.diagnostics.len();
    assert!(left_out > 0);
    assert!(
        found.note.contains(&format!("{left_out} more")),
        "{}",
        found.note
    );
}
