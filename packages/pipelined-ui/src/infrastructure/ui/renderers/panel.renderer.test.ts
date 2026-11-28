// @vitest-environment jsdom
import { render } from 'lit'
import { describe, expect, it } from 'vitest'
import { createInitialPreferences } from '../../../domain/value-objects/preferences.vo'
import type { PanelTab } from '../../../domain/value-objects/widget-state.vo'
import { createPanelRenderer } from './panel.renderer'

const USER = { id: 'me', name: 'Me' }
const namer = (id: string | null) => id ?? 'Unknown'

const panelFor = (activeTab: PanelTab, user: typeof USER | null = USER): HTMLElement => {
	const host = document.createElement('div')
	const renderer = createPanelRenderer(namer, user)
	render(renderer.renderPanel(activeTab, [], [], false, [], createInitialPreferences()), host)

	return host
}

const labelsOf = (host: HTMLElement, selector: string): string[] =>
	[...host.querySelectorAll(selector)].map(node => node.textContent?.trim() ?? '')

describe('inbox panel', () => {
	it('offers exactly the thread and doc tabs', () => {
		expect(labelsOf(panelFor('thread'), '.panel-tab')).toEqual(['Threads', 'Docs'])
	})

	it('tracks which tab is active', () => {
		expect(panelFor('thread').querySelector('.panel-tab-active')?.textContent?.trim()).toBe('Threads')
		expect(panelFor('doc').querySelector('.panel-tab-active')?.textContent?.trim()).toBe('Docs')
	})

	it('renders the docs empty state on the doc tab', () => {
		expect(panelFor('doc').querySelector('.empty-state')?.textContent).toContain('No documentation yet')
	})
})

describe('preferences panel', () => {
	// It is a standalone panel now, not a tab alongside threads and docs.
	it('shows no tab strip', () => {
		const host = panelFor('preferences')
		expect(host.querySelector('.panel-tabs')).toBeNull()
		expect(labelsOf(host, '.panel-tab')).toEqual([])
	})

	it('renders the preferences body', () => {
		expect(panelFor('preferences').querySelector('.preferences')).not.toBeNull()
	})

	it('offers a way back to the inbox', () => {
		const back = panelFor('preferences').querySelector('.header-back')
		expect(back?.getAttribute('data-panel-tab')).toBe('thread')
	})

	it('shows no thread or doc list', () => {
		expect(panelFor('preferences').querySelector('.threads-list')).toBeNull()
	})
})

describe('panel footer', () => {
	it('shows the signed-in user and a sign out button', () => {
		const host = panelFor('thread')
		expect(host.querySelector('.panel-footer-user')?.textContent?.trim()).toBe('Me')
		expect(host.querySelector('#sign-out-btn')).not.toBeNull()
	})

	it('stays on the preferences panel', () => {
		expect(panelFor('preferences').querySelector('#sign-out-btn')).not.toBeNull()
	})

	// A host app that supplies its own user signs out through its own UI.
	it('is withheld when the widget does not own the session', () => {
		expect(panelFor('thread', null).querySelector('.panel-footer')).toBeNull()
	})
})
