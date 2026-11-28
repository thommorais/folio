// @vitest-environment jsdom
import { render } from 'lit'
import { describe, expect, it } from 'vitest'
import type { WidgetPosition } from '../../../domain/value-objects/preferences.vo'
import { createInitialPreferences, WIDGET_POSITIONS } from '../../../domain/value-objects/preferences.vo'
import { createPreferencesRenderer } from './preferences.renderer'

const hostFor = (position: WidgetPosition): HTMLElement => {
	const host = document.createElement('div')
	const renderer = createPreferencesRenderer()
	render(renderer.renderPreferences({ ...createInitialPreferences(), position }), host)

	return host
}

const optionsOf = (host: HTMLElement): HTMLElement[] => [...host.querySelectorAll<HTMLElement>('.position-option')]

describe('position options', () => {
	it('offers one option per supported position', () => {
		const values = optionsOf(hostFor('bottom-right')).map(node => node.getAttribute('data-position'))
		expect(values).toEqual([...WIDGET_POSITIONS])
	})

	it('labels the centre edges', () => {
		const labels = optionsOf(hostFor('bottom-right')).map(node =>
			node.querySelector('.position-label')?.textContent?.trim(),
		)
		expect(labels).toContain('Center left')
		expect(labels).toContain('Center right')
	})

	it('gives every option a non-empty label', () => {
		for (const option of optionsOf(hostFor('bottom-right'))) {
			expect(option.querySelector('.position-label')?.textContent?.trim()).toBeTruthy()
		}
	})
})

describe('active position', () => {
	it('marks exactly the chosen position, for every position', () => {
		for (const position of WIDGET_POSITIONS) {
			const host = hostFor(position)
			const checked = optionsOf(host).filter(node => node.getAttribute('aria-checked') === 'true')

			expect(checked).toHaveLength(1)
			expect(checked[0]?.getAttribute('data-position')).toBe(position)
			expect(checked[0]?.className).toContain('position-option-active')
		}
	})
})

describe('preview marker', () => {
	// The marker is what tells the two centre options apart from the corners, so
	// each one needs its own placement rather than a shared default.
	it('places the marker distinctly for every position', () => {
		const markerClasses = WIDGET_POSITIONS.map(position => {
			const marker = hostFor(position).querySelector(`[data-position="${position}"] .position-marker`)
			return marker?.getAttribute('class') ?? ''
		})

		expect(new Set(markerClasses).size).toBe(WIDGET_POSITIONS.length)
		for (const className of markerClasses) expect(className.trim()).not.toBe('position-marker')
	})

	it('centres the marker vertically for the centre edges', () => {
		for (const position of ['center-left', 'center-right'] as const) {
			const marker = hostFor(position).querySelector(`[data-position="${position}"] .position-marker`)
			expect(marker?.getAttribute('class')).toContain('top-1/2')
		}
	})
})

describe('accessibility', () => {
	it('exposes the options as a radiogroup', () => {
		const host = hostFor('bottom-right')
		expect(host.querySelector('.position-grid')?.getAttribute('role')).toBe('radiogroup')
		for (const option of optionsOf(host)) expect(option.getAttribute('role')).toBe('radio')
	})
})
