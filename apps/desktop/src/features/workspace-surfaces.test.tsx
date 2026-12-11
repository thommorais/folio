import { createFixtureChecks } from '@thom/adapter-desktop-fixtures/checks'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import { err, ok } from '@thom/safe-return'
import { describe, expect, it } from 'vitest'
import { click, heading, mountApp, named, press, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))
const paletteInput = () => document.querySelector<HTMLInputElement>('[role="dialog"] input')

const openPalette = async () => {
	window.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', metaKey: true, bubbles: true }))
	await settle()
}

describe('Inbox', () => {
	it('groups the unread handoffs and open feedback by project', async () => {
		await mountApp('/inbox')

		expect(heading()).toBe('Inbox')
		expect(body()).toContain('Ticket with a handoff note')
		expect(body()).toContain('Scenarios')
		expect(document.querySelectorAll('[aria-label="Unread"]')).toHaveLength(1)
	})

	it('shares read status with the sidebar and Home after navigating', async () => {
		const { history } = await mountApp('/inbox')

		await click(named('Mark all read'))

		expect(document.querySelectorAll('[aria-label="Unread"]')).toHaveLength(0)
		expect(document.querySelector('a[href="/inbox"] [aria-label$="unread"]')).toBeNull()
		history.set({ value: '/' })
		await settle()
		expect(body()).toContain('Nothing waits on you.')
	})

	it('keeps the item and badge unread if persistence fails', async () => {
		await mountApp('/inbox', { inboxRead: { readIds: () => new Set(), markRead: () => err('unavailable') } })
		await click(named('Mark all read'))
		expect(document.querySelectorAll('[aria-label="Unread"]')).toHaveLength(1)
		expect(document.querySelector('a[href="/inbox"] [aria-label="1 unread"]')).not.toBeNull()
		expect(text(document.querySelector('[role="alert"]'))).toContain('Could not save the read status')
	})

	it('moves, marks read and opens with the keyboard', async () => {
		const { history } = await mountApp('/inbox')

		for (let step = 0; step < 10; step += 1) {
			if (document.querySelector('[data-selected="true"] [aria-label="Unread"]') !== null) break
			await press('j')
		}
		expect(document.querySelector('[data-selected="true"] [aria-label="Unread"]')).not.toBeNull()

		await press('e')
		await settle()
		expect(document.querySelectorAll('[aria-label="Unread"]')).toHaveLength(0)

		for (let step = 0; step < 10; step += 1) {
			if (document.querySelector('[data-selected="true"] a') !== null) break
			await press('j')
		}
		expect(document.querySelector('[data-selected="true"] a')).not.toBeNull()

		await press('Enter')
		await settle()
		expect(history.get()).not.toBe('/inbox')
	})

	it('regroups by kind', async () => {
		await mountApp('/inbox')

		await click(named('By kind'))

		expect(body()).toContain('Handoff')
		expect(body()).toContain('Log')
		expect(body()).toContain('Journal')
	})
})

describe('My work', () => {
	const ticket = {
		id: 'mine',
		slug: 'mine',
		projectId: 'folio',
		title: 'Mine to finish',
		body: '',
		status: 'in_progress' as const,
		priority: 'high' as const,
		dependsOn: [],
		relatedTo: [],
		tags: ['ui'],
		note: 'Waiting on the review',
		resolution: '',
		assignee: 'Demo User',
		archived: false,
		createdAt: new Date('2026-12-01T10:00:00Z'),
		updatedAt: new Date('2026-12-02T10:00:00Z'),
	}
	const assigned: TicketsPort = {
		list: async project => ok(project === 'folio' ? [ticket] : []),
		get: async () => ok(ticket),
		create: async () => ok(ticket),
		edit: async () => ok(ticket),
		setStatus: async () => ok(ticket),
		resolve: async () => ok(ticket),
	}
	it('explains when nothing is assigned', async () => {
		await mountApp('/my-work')

		expect(heading()).toBe('My work')
		expect(body()).toContain('No tickets are assigned to you')
	})

	it('falls back to the workspace user without an account port', async () => {
		await mountApp('/my-work', { tickets: assigned, account: undefined })

		expect(body()).toContain('Mine to finish')
	})

	it('groups assigned tickets by status', async () => {
		await mountApp('/my-work', { tickets: assigned })

		expect(body()).toContain('Mine to finish')
		expect(body()).toContain('Waiting on the review')
		expect(body()).toContain('in progress')
		expect(body()).toContain('Open 0 · In progress 1')
	})
})

describe('Checks', () => {
	it('lists the verify runs that reach the desktop', async () => {
		await mountApp('/checks')

		expect(heading()).toBe('Checks')
		expect(body()).toContain('Fixture run one')
		expect(body()).toContain('Failed')
		expect(body()).toContain('Passed')
	})

	it('says so when there is no verify bridge', async () => {
		await mountApp('/checks', { checks: undefined })

		expect(body()).toContain('folio-verify is not installed')
	})

	it('runs verify and shows the measured checks', async () => {
		await mountApp('/checks')

		await click(named('Run checks'))

		expect(body()).toContain('make test')
		expect(body()).toContain('All measured checks passed.')
	})

	it('shows the empty list when verify has no runs', async () => {
		await mountApp('/checks', { checks: createFixtureChecks([]) })

		expect(body()).toContain('No verify runs yet.')
	})
})

describe('Recent', () => {
	it('lists recent records and opens a doc', async () => {
		const { history } = await mountApp('/recent')

		expect(heading()).toBe('Recent')
		expect(body()).toContain('Real maps in this workspace top out')
		expect(body()).toContain('Architecture')

		await click(named('Architecture'))

		expect(history.get()).toBe('/projects/folio/docs/architecture')
	})
})

describe('Command palette actions', () => {
	const openPalette = async () => {
		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', metaKey: true, bubbles: true }))
		await settle()
	}

	it('navigates with an action', async () => {
		const { history } = await mountApp('/')
		await openPalette()

		const action = document.querySelector<HTMLAnchorElement>('[role="dialog"] a[href="/inbox"]')!
		action.click()
		await settle()

		expect(history.get()).toBe('/inbox')
	})

	it('filters the actions by the query', async () => {
		await mountApp('/')
		await openPalette()
		await type(document.querySelector<HTMLInputElement>('[role="dialog"] input')!, 'settings')

		expect(document.querySelector('[role="dialog"] a[href="/projects/folio/settings"]')).not.toBeNull()
		expect(document.querySelector('[role="dialog"] a[href="/inbox"]')).toBeNull()
	})
})

describe('Command palette', () => {
	it('opens on cmd+k and searches the workspace', async () => {
		await mountApp('/')
		await openPalette()

		expect(paletteInput()).not.toBeNull()
		await type(paletteInput(), 'search repository')
		await new Promise(resolve => setTimeout(resolve, 200))
		await settle()

		expect(text(document.querySelector('[role="dialog"]'))).toContain('Search repository landed')
	})

	it('opens the first result with enter', async () => {
		const { history } = await mountApp('/')
		await openPalette()
		await type(paletteInput(), 'architecture')
		await new Promise(resolve => setTimeout(resolve, 200))
		await settle()

		await press('Enter', paletteInput()!)

		expect(history.get()).toBe('/projects/folio/docs/architecture')
	})

	it('offers every result on the search page', async () => {
		const { history } = await mountApp('/')
		await openPalette()
		await type(paletteInput(), 'architecture')
		await new Promise(resolve => setTimeout(resolve, 200))
		await settle()

		await click(named('View all results'))

		expect(history.get()).toContain('/search?q=architecture')
	})

	it('closes on escape', async () => {
		await mountApp('/')
		await openPalette()

		await press('Escape', paletteInput()!)

		expect(paletteInput()).toBeNull()
	})

	it('opens from the sidebar search button', async () => {
		await mountApp('/')

		await click(document.querySelector<HTMLElement>('[aria-keyshortcuts="Meta+K"]'))

		expect(paletteInput()).not.toBeNull()
	})
})
