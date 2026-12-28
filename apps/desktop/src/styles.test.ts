import { describe, expect, it } from 'vitest'
import styles from './styles.css?raw'

type Rgb = readonly [number, number, number]

const sources = import.meta.glob<string>(['./**/*.tsx', '!./**/*.test.tsx'], {
	eager: true,
	import: 'default',
	query: '?raw',
})

const token = (name: string, theme: 'light' | 'dark') => {
	const match = new RegExp(`--folio-${name}: light-dark\\((#\\w+), (#\\w+)\\)`).exec(styles)
	const value = theme === 'light' ? match?.[1] : match?.[2]
	if (value === undefined) throw new Error(`token not found: ${name}`)
	return value
}

const channel = (hex: string, index: number) => Number.parseInt(hex.slice(1 + index * 2, 3 + index * 2), 16)

const over = (hex: string, base: Rgb): Rgb => {
	const alpha = hex.length === 9 ? channel(hex, 3) / 255 : 1
	const mix = (index: 0 | 1 | 2) => channel(hex, index) * alpha + base[index] * (1 - alpha)
	return [mix(0), mix(1), mix(2)]
}

const luminance = (color: Rgb) => {
	const linear = (value: number) =>
		value / 255 <= 0.03928 ? value / 255 / 12.92 : ((value / 255 + 0.055) / 1.055) ** 2.4
	return 0.2126 * linear(color[0]) + 0.7152 * linear(color[1]) + 0.0722 * linear(color[2])
}

const contrast = (one: Rgb, two: Rgb) => {
	const light = Math.max(luminance(one), luminance(two))
	const dark = Math.min(luminance(one), luminance(two))
	return (light + 0.05) / (dark + 0.05)
}

describe.each(['light', 'dark'] as const)('%s theme', theme => {
	const canvas = over(token('canvas', theme), [0, 0, 0])
	const selected = over(token('dim', theme), canvas)

	it.each(['fg', 'muted', 'faint', 'red', 'amber'])('keeps %s text readable', name => {
		expect(contrast(over(token(name, theme), canvas), canvas)).toBeGreaterThanOrEqual(4.5)
		expect(contrast(over(token(name, theme), selected), selected)).toBeGreaterThanOrEqual(4.5)
	})

	it.each(['canvas', 'panel', 'sidebar', 'overlay', 'dim'])('keeps text readable on %s', surface => {
		const base = over(token(surface, theme), canvas)
		for (const name of ['strong', 'fg', 'muted', 'faint', 'red', 'amber']) {
			expect(contrast(over(token(name, theme), base), base), name).toBeGreaterThanOrEqual(4.5)
		}
	})

	it.each([
		['progress', 'progress'],
		['blocked', 'blocked'],
		['pending', 'pending'],
		['done', 'done'],
	])('keeps the %s badge readable', (text, wash) => {
		const base = over(token(`wash-${wash}`, theme), canvas)
		expect(contrast(over(token(`text-${text}`, theme), base), base)).toBeGreaterThanOrEqual(4.5)
	})

	it('keeps the label of a filled button readable', () => {
		const button = over(token('fg', theme), canvas)
		expect(contrast(over(token('on-fg', theme), button), button)).toBeGreaterThanOrEqual(4.5)
	})

	it('keeps white icons and labels visible on the orange call to action', () => {
		const button = over(token('primary', theme), canvas)
		expect(token('on-primary', theme)).toBe('#ffffff')
		expect(contrast(over(token('on-primary', theme), button), button)).toBeGreaterThanOrEqual(3)
	})

	it('keeps the focus ring visible', () => {
		const ring = over(token('blue', theme), canvas)
		expect(contrast(ring, canvas)).toBeGreaterThanOrEqual(3)
		expect(contrast(ring, selected)).toBeGreaterThanOrEqual(3)
	})
})

describe('focus ring', () => {
	it('is defined for keyboard focus', () => {
		expect(styles).toMatch(/:focus-visible[^{]*\{\s*outline: 2px solid var\(--folio-blue\)/)
	})

	it('is not removed by a component', () => {
		const files = Object.entries(sources)
		expect(files.length).toBeGreaterThan(0)
		expect(files.filter(([, source]) => source.includes('outline-none')).map(([path]) => path)).toEqual([])
	})
})

describe('dark variant', () => {
	it('comes from bloom-solid, which also follows the system theme', () => {
		expect(styles).not.toContain('@custom-variant dark')
	})
})
