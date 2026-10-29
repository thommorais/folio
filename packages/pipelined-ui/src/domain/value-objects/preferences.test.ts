import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import {
	createInitialPreferences,
	isWidgetPosition,
	parsePosition,
	positionClass,
	setPosition,
	WIDGET_POSITIONS,
} from './preferences.vo'
import { createInitialState } from './widget-state.vo'

describe('WIDGET_POSITIONS', () => {
	it('offers the four corners and both centre edges', () => {
		expect([...WIDGET_POSITIONS]).toEqual([
			'top-left',
			'top-right',
			'center-left',
			'center-right',
			'bottom-left',
			'bottom-right',
		])
	})
})

describe('createInitialPreferences', () => {
	it('defaults to bottom-right, matching the previous hardcoded corner', () => {
		expect(createInitialPreferences().position).toBe('bottom-right')
	})
})

describe('isWidgetPosition', () => {
	it('accepts every valid corner', () => {
		for (const position of WIDGET_POSITIONS) expect(isWidgetPosition(position)).toBe(true)
	})

	it('rejects anything else', () => {
		expect(isWidgetPosition('middle')).toBe(false)
		expect(isWidgetPosition('')).toBe(false)
		expect(isWidgetPosition(null)).toBe(false)
		expect(isWidgetPosition(7)).toBe(false)
	})
})

describe('parsePosition', () => {
	it('returns the position when the value is valid', () => {
		expect(parsePosition('top-left', 'bottom-right')).toBe('top-left')
	})

	it('falls back for an unknown or missing value', () => {
		expect(parsePosition('nonsense', 'bottom-right')).toBe('bottom-right')
		expect(parsePosition(null, 'top-right')).toBe('top-right')
	})
})

describe('setPosition', () => {
	it('stores the chosen corner on the state', () => {
		expect(setPosition(createInitialState(), 'top-left').preferences.position).toBe('top-left')
	})

	it('leaves the rest of the preferences intact', () => {
		const state = setPosition(createInitialState(), 'top-left')
		expect(state.preferences).toEqual({ ...createInitialPreferences(), position: 'top-left' })
	})
})

describe('positionClass', () => {
	it('maps each corner to a distinct dock class', () => {
		const classes = WIDGET_POSITIONS.map(positionClass)
		expect(new Set(classes).size).toBe(WIDGET_POSITIONS.length)
	})

	it('names the corner in the class', () => {
		expect(positionClass('top-left')).toContain('top-left')
	})
})

describe('dock styles', () => {
	// A position with no `.dock-*` rule parses and renders fine but leaves the
	// dock unpositioned, so the stylesheet is checked against the list directly.
	it('has a rule for every position', () => {
		const styles = readFileSync(new URL('../../infrastructure/ui/styles/tailwind.css', import.meta.url), 'utf8')

		for (const position of WIDGET_POSITIONS) {
			expect(styles, `missing .${positionClass(position)}`).toContain(`.${positionClass(position)}`)
		}
	})
})
