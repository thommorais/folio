use folio_verify::capture::{Capture, shorten};

#[test]
fn a_short_output_is_complete() {
    let mut capture = Capture::new(8);
    capture.push(b"abc");
    capture.push(b"defgh");

    assert_eq!(capture.left_out(), 0);
    assert_eq!(capture.text(), "abcdefgh");
}

#[test]
fn a_long_output_keeps_its_start_and_its_end_and_counts_the_rest() {
    for size in [1, 3, 26] {
        let mut capture = Capture::new(8);
        for part in b"abcdefghijklmnopqrstuvwxyz".chunks(size) {
            capture.push(part);
            assert!(capture.held() <= 8, "{}", capture.held());
        }

        assert_eq!(capture.left_out(), 18, "{size}");
        assert_eq!(
            capture.text(),
            "abcd\n… 18 bytes left out …\nwxyz",
            "{size}"
        );
    }
}

#[test]
fn a_text_is_shortened_between_characters() {
    assert_eq!(shorten("short".into(), 8), "short");
    assert_eq!(shorten("aéééééb".into(), 6), "aé\n… 6 bytes left out …\néb");
}
