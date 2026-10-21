package kit

import (
	"image/color"
	"testing"
)

func near(a, b color.NRGBA) bool {
	d := func(x, y uint8) int {
		if x > y {
			return int(x - y)
		}
		return int(y - x)
	}
	return d(a.R, b.R) <= 1 && d(a.G, b.G) <= 1 && d(a.B, b.B) <= 1
}

func TestOKLCHReferencePoints(t *testing.T) {
	cases := []struct {
		l, c, h float64
		want    color.NRGBA
	}{
		{100, 0, 0, color.NRGBA{255, 255, 255, 255}},
		{0, 0, 0, color.NRGBA{0, 0, 0, 255}},
		{62.7955, 0.257683, 29.2339, color.NRGBA{255, 0, 0, 255}},
		{86.6440, 0.294827, 142.4953, color.NRGBA{0, 255, 0, 255}},
		{45.2014, 0.313214, 264.0520, color.NRGBA{0, 0, 255, 255}},
	}
	for _, tc := range cases {
		if got := oklch(tc.l, tc.c, tc.h); !near(got, tc.want) {
			t.Errorf("oklch(%v %v %v) = %v, want %v", tc.l, tc.c, tc.h, got, tc.want)
		}
	}
}
