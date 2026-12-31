use std::time::Duration;

use claude_runner::{Error, Request, ask};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Answer {
    text: String,
}

fn answer(reply: Result<&str, &str>) -> Result<Answer, Error> {
    ask(Request::default(), |_| {
        reply
            .map(|text| text.as_bytes().to_vec())
            .map_err(String::from)
    })
}

#[test]
fn builds_the_call_from_the_request() {
    let request = Request {
        bin: "claude",
        model: "m",
        dir: "/repo".into(),
        system: "be brief",
        schema: "{}",
        tools: "Read",
        budget: "0.25",
        timeout: Duration::from_secs(9),
        prompt: "hello".into(),
        extra: vec!["--add-dir".into(), "/shots".into()],
        env: &["INNER"],
    };

    let _ = ask::<Answer>(request, |call| {
        assert_eq!(
            call.argv.join(" "),
            "claude -p --model m --output-format json --json-schema {} --tools Read \
             --permission-mode dontAsk --no-session-persistence --max-budget-usd 0.25 \
             --system-prompt be brief --add-dir /shots"
        );
        assert_eq!(call.dir.to_str(), Some("/repo"));
        assert_eq!(call.stdin, "hello");
        assert_eq!(call.timeout, Duration::from_secs(9));
        assert_eq!(call.env, [("INNER".to_string(), "1".to_string())]);
        Err("stop".to_string())
    });
}

#[test]
fn reads_the_structured_output() {
    let found = answer(Ok(
        r#"{"is_error":false,"structured_output":{"text":"yes"}}"#,
    ))
    .unwrap();

    assert_eq!(found.text, "yes");
}

#[test]
fn says_why_there_is_no_answer() {
    for (reply, want) in [
        (Err("no answer within 9s"), "claude: no answer within 9s"),
        (
            Ok(r#"{"is_error":true,"subtype":"error_max_budget_usd"}"#),
            "claude returned an error: error_max_budget_usd",
        ),
        (Ok("{}"), "claude returned no structured output"),
        (
            Ok(r#"{"structured_output":null}"#),
            "claude returned no structured output",
        ),
    ] {
        assert_eq!(answer(reply).unwrap_err().to_string(), want);
    }
    assert!(matches!(answer(Ok("not json")), Err(Error::Json(_))));
}
