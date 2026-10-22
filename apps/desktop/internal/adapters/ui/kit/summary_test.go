package kit

import (
	"testing"

	"fyne.io/fyne/v2"
)

func TestSummaryStacksPreviewAndMeta(t *testing.T) {
	newTestApp(t)
	meta := NewText("Jan 2", TextSmall)

	full := NewSummary("Shipped the **summary**.", 3, SizeNameTextSmall, meta).(*fyne.Container)
	if len(full.Objects) != 2 || full.Objects[1] != meta {
		t.Fatalf("objects %v", full.Objects)
	}
	if _, ok := full.Objects[0].(*fyne.Container).Layout.(*clampLayout); !ok {
		t.Fatalf("first object is not a clamped preview: %T", full.Objects[0])
	}

	blank := NewSummary("  \n", 3, SizeNameTextSmall, meta).(*fyne.Container)
	if len(blank.Objects) != 1 || blank.Objects[0] != meta {
		t.Fatalf("blank body objects %v", blank.Objects)
	}

	bare := NewSummary("Body", 3, SizeNameTextSmall, nil).(*fyne.Container)
	if len(bare.Objects) != 1 {
		t.Fatalf("no meta objects %v", bare.Objects)
	}
}

func TestMetaLineSeparatesPartsWithDots(t *testing.T) {
	newTestApp(t)
	a, b := NewText("a", TextSmall), NewText("b", TextSmall)

	line := MetaLine(a, b).(*fyne.Container)
	if len(line.Objects) != 3 || line.Objects[0] != a || line.Objects[2] != b {
		t.Fatalf("objects %v", line.Objects)
	}
	if dot, ok := line.Objects[1].(*Text); !ok || dot.Text != "·" {
		t.Fatalf("separator %#v", line.Objects[1])
	}
	if one := MetaLine(a).(*fyne.Container); len(one.Objects) != 1 {
		t.Fatalf("single part objects %v", one.Objects)
	}
}
