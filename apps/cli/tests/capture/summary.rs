use crate::support::{folio, json, transcript, workspace};

#[test]
fn a_second_handoff_summary_keeps_the_handoffs_readable() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");
    folio(
        &root,
        &["ticket", "create", "Callback", "--project", "acme-web"],
    );
    folio(&root, &["capture", "import", file.to_str().unwrap()]);
    folio(
        &root,
        &[
            "session",
            "attach",
            "abc",
            "callback",
            "--project",
            "acme-web",
        ],
    );
    let summarize = || {
        json(
            &root,
            &[
                "session",
                "summarize",
                "abc",
                "--handoff",
                "--outcome",
                "failed",
                "--project",
                "acme-web",
            ],
        )
    };

    let first = summarize();
    let second = summarize();

    assert_eq!(first["id"], second["id"]);
    let handoffs = json(&root, &["handoff", "list", "--project", "acme-web"]);
    assert_eq!(handoffs.as_array().unwrap().len(), 1);
    assert_eq!(handoffs[0]["meta"]["outcome"], "failed");
}
