package kit

import (
	"image/color"
	"math"
)

var (
	ToneOrange  = oklch(70.5, 0.213, 47.604)
	ToneAmber   = oklch(76.9, 0.188, 70.08)
	ToneEmerald = oklch(69.6, 0.17, 162.48)
	ToneTeal    = oklch(70.4, 0.14, 182.503)
	ToneSky     = oklch(68.5, 0.169, 237.323)
	ToneIndigo  = oklch(58.5, 0.233, 277.117)
	ToneViolet  = oklch(60.6, 0.25, 292.717)
	ToneRose    = oklch(64.5, 0.246, 16.439)
)

func oklch(lightness, chroma, hue float64) color.NRGBA {
	l := lightness / 100
	h := hue * math.Pi / 180
	a, b := chroma*math.Cos(h), chroma*math.Sin(h)

	l_ := l + 0.3963377774*a + 0.2158037573*b
	m_ := l - 0.1055613458*a - 0.0638541728*b
	s_ := l - 0.0894841775*a - 1.2914855480*b
	l3, m3, s3 := l_*l_*l_, m_*m_*m_, s_*s_*s_

	r := 4.0767416621*l3 - 3.3077115913*m3 + 0.2309699292*s3
	g := -1.2684380046*l3 + 2.6097574011*m3 - 0.3413193965*s3
	bl := -0.0041960863*l3 - 0.7034186147*m3 + 1.7076147010*s3

	return color.NRGBA{R: gamma(r), G: gamma(g), B: gamma(bl), A: 0xFF}
}

func gamma(linear float64) uint8 {
	linear = math.Max(0, math.Min(1, linear))
	if linear <= 0.0031308 {
		return channel(12.92 * linear)
	}
	return channel(1.055*math.Pow(linear, 1/2.4) - 0.055)
}
