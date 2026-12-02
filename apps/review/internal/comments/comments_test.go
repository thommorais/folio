package comments

import (
	"slices"
	"strings"
	"testing"

	"folio/review/internal/review"
)

const diff = `diff --git a/gate.ts b/gate.ts
index 1111111..2222222 100644
--- a/gate.ts
+++ b/gate.ts
@@ -10,4 +10,5 @@ export const gate = () => {
 const user = load()
-if (!user) throw new Error('no user')
+if (!user) return null
+const plan = user.plan
 return plan
\ No newline at end of file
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
`

func TestRenderShowsEachFileWithItsHunks(t *testing.T) {
	got := Render(diff, []NewFile{{Path: "fresh.go", Content: "package fresh\n\nfunc F() {}\n"}})

	for _, want := range []string{
		"## gate.ts\n@@ -10,4 +10,5 @@ export const gate = () => {\n const user = load()\n-if (!user) throw new Error('no user')\n+if (!user) return null\n+const plan = user.plan\n return plan\n",
		"## old.ts\n@@ -1,2 +0,0 @@\n-export const old = 1\n-export const older = 2\n",
		"## logo.png\n# binary, no line comments\n",
		"## fresh.go\n@@ -0,0 +1,3 @@\n+package fresh\n+\n+func F() {}\n",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("missing %q in:\n%s", want, got)
		}
	}
	if strings.Contains(got, "b.ts") || strings.Contains(got, "Rcmb") || strings.Contains(got, "No newline") {
		t.Errorf("a rename without changes, binary data or a git note leaked:\n%s", got)
	}
	if !strings.HasPrefix(got, "# ") {
		t.Errorf("want the instructions first:\n%s", got)
	}
}

func TestParseTiesEachCommentToTheLineAboveIt(t *testing.T) {
	buffer := Render(diff, []NewFile{{Path: "fresh.go", Content: "package fresh\n\nfunc F() {}\n"}})
	buffer = strings.Replace(buffer, "+if (!user) return null\n", "+if (!user) return null\n> This hides the error.\n> Throw instead.\n", 1)
	buffer = strings.Replace(buffer, "-export const older = 2\n", "-export const older = 2\n> Who still imports this?\n", 1)
	buffer = strings.Replace(buffer, "+func F() {}\n", "+func F() {}\n>Add a test.\n", 1)
	buffer = strings.Replace(buffer, " return plan\n", " return plan\n>   \n", 1)

	got, err := Parse(buffer)
	if err != nil {
		t.Fatal(err)
	}

	want := []review.Comment{
		{File: "gate.ts", Line: 11, Side: "new", Code: "if (!user) return null", Text: "This hides the error.\nThrow instead."},
		{File: "old.ts", Line: 2, Side: "old", Code: "export const older = 2", Text: "Who still imports this?"},
		{File: "fresh.go", Line: 3, Side: "new", Code: "func F() {}", Text: "Add a test."},
	}
	if !slices.Equal(got, want) {
		t.Fatalf("comments\n%+v\nwant\n%+v", got, want)
	}
}

func TestParseCountsALineTheEditorStrippedToEmpty(t *testing.T) {
	buffer := "## a.go\n@@ -1,3 +1,3 @@\n package a\n\n-var x = 1\n+var x = 2\n> Why 2?\n"

	got, err := Parse(buffer)
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != 1 || got[0].Line != 3 || got[0].Side != "new" {
		t.Fatalf("comments %+v", got)
	}
}

func TestParseFindsNoCommentsInAnUntouchedBuffer(t *testing.T) {
	got, err := Parse(Render(diff, nil))
	if err != nil || len(got) != 0 {
		t.Fatalf("comments %+v, %v", got, err)
	}
}

func TestParseRefusesACommentAboveEveryLine(t *testing.T) {
	_, err := Parse("> Too early.\n## a.go\n@@ -1 +1 @@\n+x\n")
	if err == nil || !strings.Contains(err.Error(), "line 1") {
		t.Fatalf("err %v", err)
	}
}
