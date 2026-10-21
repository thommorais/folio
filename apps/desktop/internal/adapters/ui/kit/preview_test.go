package kit

import (
	"reflect"
	"testing"
)

func TestFlattenMarkdown(t *testing.T) {
	cases := []struct {
		in   string
		want []run
	}{
		{"plain text", []run{{text: "plain text"}}},
		{"# Title\n\nBody **bold** end.", []run{{text: "Title Body "}, {text: "bold", strong: true}, {text: " end."}}},
		{"- one\n- two", []run{{text: "one two"}}},
		{"Use `go test` now", []run{{text: "Use "}, {text: "go test", code: true}, {text: " now"}}},
		{"see [docs](http://x) ![img](y.png)\n\n---\n\nafter", []run{{text: "see docs after"}}},
		{"line one\nline two", []run{{text: "line one line two"}}},
		{"```\nfenced code\n```", []run{{text: "fenced code", code: true}}},
	}
	for _, tc := range cases {
		if got := flatten(tc.in); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("flatten(%q) = %+v, want %+v", tc.in, got, tc.want)
		}
	}
}
