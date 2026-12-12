use folio_review::comments::{NewFile, parse, render};
use folio_review::review::Comment;

const DIFF: &str = "diff --git a/gate.ts b/gate.ts
index 1111111..2222222 100644
--- a/gate.ts
+++ b/gate.ts
@@ -10,4 +10,5 @@ export const gate = () => {
 const user = load()
-if (!user) throw new Error('no user')
+if (!user) return null
+const plan = user.plan
 return plan
\\ No newline at end of file
diff --git a/old.ts b/old.ts
deleted file mode 100644
index 3333333..0000000
--- a/old.ts
+++ /dev/null
@@ -1,2 +0,0 @@
-export const old = 1
-export const older = 2
diff --git a/logo.png b/logo.png
index 4444444..5555555 100644
GIT binary patch
literal 10
Rcmb=d

diff --git a/a.ts b/b.ts
similarity 100%
rename from a.ts
rename to b.ts
";

fn fresh() -> Vec<NewFile> {
    vec![NewFile {
        path: "fresh.go".into(),
        content: "package fresh\n\nfunc F() {}\n".into(),
    }]
}

#[test]
fn render_shows_each_file_with_its_hunks() {
    let got = render(DIFF, &fresh());

    for want in [
        "## gate.ts\n@@ -10,4 +10,5 @@ export const gate = () => {\n const user = load()\n-if (!user) throw new Error('no user')\n+if (!user) return null\n+const plan = user.plan\n return plan\n",
        "## old.ts\n@@ -1,2 +0,0 @@\n-export const old = 1\n-export const older = 2\n",
        "## logo.png\n# binary, no line comments\n",
        "## fresh.go\n@@ -0,0 +1,3 @@\n+package fresh\n+\n+func F() {}\n",
    ] {
        assert!(got.contains(want), "missing {want:?} in:\n{got}");
    }
    assert!(!got.contains("b.ts"), "{got}");
    assert!(!got.contains("Rcmb"), "{got}");
    assert!(!got.contains("No newline"), "{got}");
    assert!(got.starts_with("# "), "{got}");
}

#[test]
fn parse_ties_each_comment_to_the_line_above_it() {
    let buffer = render(DIFF, &fresh())
        .replacen(
            "+if (!user) return null\n",
            "+if (!user) return null\n> This hides the error.\n> Throw instead.\n",
            1,
        )
        .replacen(
            "-export const older = 2\n",
            "-export const older = 2\n> Who still imports this?\n",
            1,
        )
        .replacen("+func F() {}\n", "+func F() {}\n>Add a test.\n", 1)
        .replacen(" return plan\n", " return plan\n>   \n", 1);

    let got = parse(&buffer).unwrap();

    let comment = |file: &str, line, side: &str, code: &str, text: &str| Comment {
        file: file.into(),
        line,
        side: side.into(),
        code: code.into(),
        text: text.into(),
    };
    assert_eq!(
        got,
        vec![
            comment(
                "gate.ts",
                11,
                "new",
                "if (!user) return null",
                "This hides the error.\nThrow instead."
            ),
            comment(
                "old.ts",
                2,
                "old",
                "export const older = 2",
                "Who still imports this?"
            ),
            comment("fresh.go", 3, "new", "func F() {}", "Add a test."),
        ]
    );
}

#[test]
fn parse_counts_a_line_the_editor_stripped_to_empty() {
    let got = parse("## a.go\n@@ -1,3 +1,3 @@\n package a\n\n-var x = 1\n+var x = 2\n> Why 2?\n")
        .unwrap();

    assert_eq!(got.len(), 1);
    assert_eq!(got[0].line, 3);
    assert_eq!(got[0].side, "new");
}

#[test]
fn parse_finds_no_comments_in_an_untouched_buffer() {
    assert!(parse(&render(DIFF, &[])).unwrap().is_empty());
}

#[test]
fn parse_refuses_a_comment_above_every_line() {
    let err = parse("> Too early.\n## a.go\n@@ -1 +1 @@\n+x\n").unwrap_err();

    assert!(err.to_string().contains("line 1"), "{err}");
}

#[test]
fn render_marks_an_untracked_binary_file() {
    let got = render(
        "",
        &[NewFile {
            path: "blob.bin".into(),
            content: "a\0b".into(),
        }],
    );

    assert!(
        got.contains("## blob.bin\n# binary, no line comments\n"),
        "{got}"
    );
}
