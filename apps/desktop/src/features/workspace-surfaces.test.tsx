import { createFixtureChecks } from '@thom/adapter-desktop-fixtures/checks'
import type { CheckRun } from '@thom/desktop-core/domain/check'
import type { TicketStatus } from '@thom/desktop-core/domain/ticket'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import { err, ok } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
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

	const withStatus = (status: TicketStatus) => ({
		...ticket,
		id: status,
		slug: status,
		title: `A ${status} one`,
		status,
		note: '',
	})
	const mixed: TicketsPort = {
		...assigned,
		list: async project =>
			ok(
				project === 'folio'
					? (['cancelled', 'done', 'open', 'pending', 'blocked', 'in_progress'] as const).map(withStatus)
					: [],
			),
	}
	const groupButtons = () => [...document.querySelectorAll<HTMLElement>('main h2 button')]
	const rows = () => [...document.querySelectorAll('main section li')]

	it('puts the active work first and the closed work last', async () => {
		await mountApp('/my-work', { tickets: mixed })

		expect(groupButtons().map(text)).toEqual(['in progress1', 'blocked1', 'pending1', 'open1', 'done1', 'cancelled1'])
	})

	it('starts with the done group closed and opens it with a click', async () => {
		await mountApp('/my-work', { tickets: mixed })
		const done = () => groupButtons().find(button => text(button) === 'done1')

		expect(done()?.getAttribute('aria-expanded')).toBe('false')
		expect(body()).not.toContain('A done one')

		await click(done() ?? null)
		expect(done()?.getAttribute('aria-expanded')).toBe('true')
		expect(body()).toContain('A done one')

		await click(done() ?? null)
		expect(body()).not.toContain('A done one')
	})

	it('shows the status on a row only when the group does not', async () => {
		await mountApp('/my-work', { tickets: assigned })

		expect(rows()).toHaveLength(1)
		const statusIcon = () => rows()[0]?.querySelector('[role="img"][aria-label="In progress"] svg')
		const priorityIcon = () => rows()[0]?.querySelector('[role="img"][aria-label="Priority: high"] svg')
		expect(statusIcon()).toBeNull()
		expect(priorityIcon()).not.toBeNull()

		await click(named('By project'))
		expect(statusIcon()).not.toBeNull()
		expect(priorityIcon()).not.toBeNull()
	})

	it('leaves the note empty when a ticket has none', async () => {
		await mountApp('/my-work', { tickets: mixed })

		expect(body()).not.toContain('no status note')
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

	it.each([
		['four', 'Incomplete'],
		['five', 'Cancelled'],
		['six', 'Error'],
	])('names the outcome of run %s in the list and in the report', async (id, label) => {
		await mountApp(`/checks?run=${id}`)

		const row = [...document.querySelectorAll('main li')].find(item => text(item).includes(`Fixture run ${id}`))
		expect(text(row ?? null)).toContain(label)
		const title = [...document.querySelectorAll('main h2')].find(item => text(item) === `Fixture run ${id}`)
		expect(text(title?.parentElement ?? null)).toContain(label)
	})

	it.each([
		['passed', 'success', 'Verify passed: Live run'],
		['incomplete', 'warning', 'Verify incomplete: Live run'],
		['cancelled', 'default', 'Verify cancelled: Live run'],
		['error', 'error', 'Verify could not run a check: Live run'],
	] as const)('reports a run that ends as %s with a %s toast', async (status, kind, title) => {
		let runs: readonly CheckRun[] = []
		let changed = () => {}
		const checks = {
			...createFixtureChecks([], []),
			list: async () => ok(runs),
			watch: (listener: () => void) => {
				const previous = changed
				changed = () => {
					previous()
					listener()
				}
				return () => {}
			},
		}
		await mountApp('/', { checks })

		runs = [{ id: 'r1', goal: 'Live run', repo: 'acme', status, startedAt: new Date() }]
		changed()
		await settle()

		const toasts = [...document.querySelectorAll<HTMLElement>('[data-slot="toast-item"]')]
		expect(toasts.map(toast => toast.dataset.type)).toEqual([kind])
		expect(text(toasts[0] ?? null)).toContain(title)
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

	it('lists a waiting review and copies the command that shows it', async () => {
		const writeText = vi.fn(async () => {})
		Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true })
		const review = { id: 'rv_1', repo: 'acme', dir: "/work/it's acme", goal: 'Green labels', at: new Date() }
		await mountApp('/checks', { checks: createFixtureChecks([], [review]) })

		expect(body()).toContain('Waiting for your decision')
		expect(body()).toContain('Green labels')

		await click(named('Copy the command that shows this review'))

		expect(writeText).toHaveBeenCalledWith(String.raw`cd '/work/it'\''s acme' && folio-review status rv_1`)
		expect(document.querySelector('main [role="status"]')?.textContent).toBe('Copied')
	})

	it('hides the waiting section when no review waits', async () => {
		await mountApp('/checks', { checks: createFixtureChecks([], []) })

		expect(body()).not.toContain('Waiting for your decision')
	})

	it('updates the page and the sidebar when the backend reports a change', async () => {
		const watchers = new Set<() => void>()
		const run = { id: 'r1', goal: 'Live run', repo: 'acme', startedAt: new Date() }
		let status: 'running' | 'failed' = 'running'
		const checks = {
			...createFixtureChecks([], []),
			list: async () => ok([{ ...run, status }]),
			watch: (changed: () => void) => {
				watchers.add(changed)
				return () => watchers.delete(changed)
			},
		}
		const { history } = await mountApp('/checks', { checks })
		const badge = () => text(document.querySelector('a[href="/checks"]'))

		expect(body()).toContain('Running')
		expect(badge()).not.toContain('failed')

		status = 'failed'
		for (const changed of watchers) changed()
		await settle()

		expect(body()).toContain('Failed')
		expect(body()).not.toContain('Running')
		expect(badge()).toContain('1 failed')

		const mounted = watchers.size
		history.set({ value: '/' })
		await settle()
		expect(watchers.size).toBe(mounted - 1)
	})

	it('reports a run in one toast when it ends and opens it from there', async () => {
		const watchers = new Set<() => void>()
		const check = { command: '', source: '', output: '' }
		const old = { id: 'r0', goal: 'Old run', repo: 'acme', status: 'passed' as const, startedAt: new Date(0) }
		const run = { id: 'r1', goal: 'Live run', repo: 'acme', startedAt: new Date() }
		let status: 'running' | 'failed' = 'running'
		const checks = {
			...createFixtureChecks([], []),
			list: async () =>
				ok([
					{
						...run,
						status,
						checks: [
							{ ...check, name: 'types', status: 'pass' as const },
							{ ...check, name: 'web:test', status: 'fail' as const },
						],
						notConfigured: ['security'],
					},
					old,
				]),
			watch: (changed: () => void) => {
				watchers.add(changed)
				return () => watchers.delete(changed)
			},
		}
		const { history } = await mountApp('/', { checks })
		const toasts = () => [...document.querySelectorAll<HTMLElement>('[data-slot="toast-item"]')]
		const change = async () => {
			for (const changed of watchers) changed()
			await settle()
		}

		await change()
		expect(toasts()).toEqual([])

		status = 'failed'
		await change()
		await change()

		expect(toasts()).toHaveLength(1)
		expect(text(toasts()[0])).toContain('Verify failed: Live run')
		expect(text(toasts()[0])).toContain('acme · Failed: web:test · 1 passed · 1 not configured')

		await click(named('Report', toasts()[0]))

		expect(history.get()).toBe('/checks?run=r1')
		expect(text(document.querySelector('main h2'))).toBe('Live run')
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
