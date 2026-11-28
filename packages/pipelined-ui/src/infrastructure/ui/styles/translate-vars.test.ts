import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { WIDGET_POSITIONS } from '../../../domain/value-objects/preferences.vo'

// Read from disk: Tailwind's Vite plugin owns `.css` imports and hands Vitest an
// empty string for both `?inline` and `?raw`.
const source = readFileSync(new URL('./tailwind.css', import.meta.url), 'utf8')
const built = (): string => {
	const bundle = readFileSync(new URL('../../../../dist/index.js', import.meta.url), 'utf8')
	const literals = bundle.match(/"(?:[^"\\]|\\.){5000,}"/g) ?? []
	return literals.map(text => JSON.parse(text) as string).find(text => text.includes('.dock-center-left')) ?? ''
}

/*
 * Tailwind ships the same defaults inside an `@supports` query aimed at Safari
 * and Firefox, which Chrome skips. Those blocks are removed before asserting so
 * a passing test means an unconditional rule, not Tailwind's conditional one.
 */
const withoutSupports = (css: string): string => {
	let out = ''
	let index = 0

	while (index < css.length) {
		if (!css.startsWith('@supports', index)) {
			out += css[index]
			index += 1
			continue
		}

		let cursor = css.indexOf('{', index) + 1
		let depth = 1
		while (cursor < css.length && depth > 0) {
			if (css[cursor] === '{') depth += 1
			else if (css[cursor] === '}') depth -= 1
			cursor += 1
		}
		index = cursor
	}

	return out
}

describe('centre dock positions', () => {
	it('centres vertically with a translate', () => {
		const centre = source.match(/\.dock-center-left,\s*\.dock-center-right\s*\{[^}]*\}/)

		expect(centre).not.toBeNull()
		expect(centre?.[0]).toContain('-translate-y-1/2')
	})

	it('positions every dock corner', () => {
		for (const position of WIDGET_POSITIONS) expect(source).toContain(`.dock-${position}`)
	})
})

/*
 * Tailwind v4 compiles translate utilities to
 * `translate: var(--tw-translate-x) var(--tw-translate-y)` and gives those
 * variables their initial value through `@property`, which the spec has the
 * browser ignore inside a shadow tree. Unseeded, `--tw-translate-x` resolves to
 * nothing, the whole declaration is invalid and the translate silently vanishes.
 * The shadow-dom-properties Vite plugin mirrors those defaults into a plain
 * rule; these guard its output, since the source stylesheet cannot show it.
 *
 * Verified in a browser against the built sheet: `translate` computes to
 * `0px -50%` on `.dock-center-left`, and to `none` when the defaults are absent.
 */
describe('built stylesheet', () => {
	it('seeds the translate variables unconditionally', () => {
		const sheet = built()
		expect(sheet, 'no built sheet found -- run `vite build` first').not.toBe('')

		const unconditional = withoutSupports(sheet)
		for (const axis of ['x', 'y']) {
			expect(unconditional, `--tw-translate-${axis} needs a default outside @supports`).toMatch(
				new RegExp(`--tw-translate-${axis}:\\s*0`),
			)
		}
	})

	it('seeds them on a selector that reaches every element in the shadow root', () => {
		const rule = withoutSupports(built()).match(/([^{}]{0,60})\{--tw-translate-x:0/)

		expect(rule, 'expected an unconditional rule opening with the translate defaults').not.toBeNull()
		// `:host` alone would not reach children: the properties are `inherits: false`.
		expect(rule?.[1]).toContain('*')
	})

	it('still references the variables it seeds', () => {
		expect(built()).toContain('translate:var(--tw-translate-x) var(--tw-translate-y)')
	})
})
