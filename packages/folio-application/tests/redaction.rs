use folio_application::check_logs::{MAX_LOG_BYTES, cut, redact};

fn secret(prefix: &str, length: usize) -> String {
    format!("{prefix}{}", "a1B2c3D4".repeat(8)[..length].to_uppercase())
}

#[test]
fn known_secret_formats_are_replaced() {
    let jwt = format!("eyJ{0}.eyJ{0}.{0}", "a1B2c3D4e5F6");
    let key = |body: &str| {
        let name = "PRIVATE KEY-----";
        format!("-----BEGIN RSA {name}\n{body}\n-----END RSA {name}")
    };
    for (text, hidden) in [
        (secret("AKIA", 16), secret("AKIA", 16)),
        (secret("ghp_", 36), secret("ghp_", 36)),
        (secret("github_pat_", 40), secret("github_pat_", 40)),
        (secret("glpat-", 20), secret("glpat-", 20)),
        (secret("xoxb-", 30), secret("xoxb-", 30)),
        (secret("sk-ant-", 40), secret("sk-ant-", 40)),
        (secret("sk_live_", 24), secret("sk_live_", 24)),
        (secret("AIza", 35), secret("AIza", 35)),
        (secret("npm_", 36), secret("npm_", 36)),
        (jwt.clone(), jwt),
        (key("MIIEabc\nMIIEdef"), "MIIE".into()),
        (
            "Authorization: Bearer abcdef0123456789xyz".into(),
            "abcdef0123456789xyz".into(),
        ),
        ("postgres://app:hunter2@db:5432/x".into(), "hunter2".into()),
        ("redis://:hunter2@cache:6379".into(), "hunter2".into()),
        ("DB_PASSWORD=correcthorse".into(), "correcthorse".into()),
        (
            r#"{"apiKey": "correcthorse"}"#.into(),
            "correcthorse".into(),
        ),
        ("client_secret: correcthorse".into(), "correcthorse".into()),
        (
            "\u{1b}[32mAPI_TOKEN\u{1b}[0m=correcthorse".into(),
            "correcthorse".into(),
        ),
        ("Set-Cookie: sid=abc123; Path=/".into(), "abc123".into()),
    ] {
        let (clean, count) = redact(&format!("before\n{text}\nafter"));

        assert!(!clean.contains(&hidden), "{text}: {clean}");
        assert!(clean.contains("[redacted]"), "{text}: {clean}");
        assert!(
            clean.starts_with("before\n") && clean.ends_with("\nafter"),
            "{clean}"
        );
        assert_eq!(count, 1, "{text}: {clean}");
    }
}

#[test]
fn a_private_key_without_its_end_is_replaced_to_the_end() {
    let (clean, count) = redact(&format!("x\n-----BEGIN {}-----\nMIIEabc", "PRIVATE KEY"));

    assert_eq!((clean.as_str(), count), ("x\n[redacted]", 1));
}

#[test]
fn ordinary_output_stays() {
    let text = "test tokens::parse ... FAILED\nleft: 1, right: 2\nhttps://example.com/a:b\nsrc/auth.rs:10:4\nunexpected token: `;`";

    assert_eq!(redact(text), (text.to_string(), 0));
}

#[test]
fn a_long_log_keeps_its_start_and_its_end() {
    let text = format!("start\n{}\nend", "é\n".repeat(MAX_LOG_BYTES));

    let (kept, was_cut) = cut(&text);

    assert!(was_cut);
    assert!(kept.len() <= MAX_LOG_BYTES + 100, "{}", kept.len());
    assert!(kept.starts_with("start\n") && kept.ends_with("\nend"));
    assert!(kept.contains("the middle of this output is left out"));
    assert_eq!(cut("short"), ("short".into(), false));
}
