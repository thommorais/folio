package kit

import (
	"image/color"
	"testing"
)

func TestHSLMatchesCSS(t *testing.T) {
	cases := []struct {
		h, s, l float64
		want    color.NRGBA
	}{
		{0, 0, 100, color.NRGBA{255, 255, 255, 255}},
		{0, 0, 7, color.NRGBA{18, 18, 18, 255}},
		{240, 5.9, 10, color.NRGBA{24, 24, 27, 255}},
		{0, 84.2, 60.2, color.NRGBA{239, 68, 68, 255}},
		{45, 18, 96, color.NRGBA{247, 246, 243, 255}},
	}
	for _, tc := range cases {
		if got := hsl(tc.h, tc.s, tc.l); got != tc.want {
			t.Errorf("hsl(%v, %v, %v) = %v, want %v", tc.h, tc.s, tc.l, got, tc.want)
		}
	}
}

func TestWithAlpha(t *testing.T) {
	got := withAlpha(color.NRGBA{10, 20, 30, 255}, 0.5)
	if got != (color.NRGBA{10, 20, 30, 128}) {
		t.Fatalf("got %v", got)
	}
}
