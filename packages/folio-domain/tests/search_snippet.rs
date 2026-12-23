use folio_domain::search_snippet;

#[test]
fn leaves_out_the_title_that_starts_the_text() {
    assert_eq!(
        search_snippet(
            "Architecture",
            "Architecture # Architecture\n\n## Layers\nThe domain has no dependencies.",
            &["architecture"],
        ),
        "Layers The domain has no dependencies."
    );
}

#[test]
fn keeps_a_longer_word_that_starts_like_the_title() {
    assert_eq!(
        search_snippet("Plan", "Plan Planning starts here.", &["plan"]),
        "Planning starts here."
    );
}

#[test]
fn shows_the_words_around_the_match_in_their_own_case() {
    let before = "one two three four five six seven eight nine ten ".repeat(3);
    let after = " alpha beta gamma delta".repeat(20);
    let text = format!("Title {before}The Socket lives here{after}");

    let snippet = search_snippet("Title", &text, &["missing", "socket"]);

    assert!(snippet.contains("The Socket lives here"), "{snippet}");
    assert!(
        snippet.starts_with('…') && snippet.ends_with('…'),
        "{snippet}"
    );
    assert!(!snippet.contains("Title"));
    assert!(snippet.chars().count() <= 162);
    let first = snippet.trim_start_matches('…').split(' ').next().unwrap();
    assert!(before.split(' ').any(|word| word == first), "{snippet}");
}

#[test]
fn is_empty_when_there_is_only_a_title() {
    assert_eq!(search_snippet("Title", "Title ", &["title"]), "");
}

#[test]
fn handles_letters_that_change_length_in_lowercase() {
    let text = format!("Title {}needle", "İ".repeat(80));
    assert!(search_snippet("Title", &text, &["needle"]).contains("needle"));
}
