import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureFeedback } from '@thom/adapter-desktop-fixtures/feedback'
import { err } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { click, heading, linkTo, settle, mountApp, named, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))

describe('Project overview', () => {
	it('shows the health strip and the digest for the project', async () => {
		await mountApp('/projects/folio')

		expect(heading()).toBe('folio')
		expect(body()).toContain('In flight')
		expect(body()).toContain('Blocked')
		expect(body()).toContain('Waiting on you')
		expect(body()).toContain('Last agent activity')
		expect(body()).toContain('Recent activity')
		expect(body()).toContain('Real maps in this workspace top out')
	})

	it('marks the digest as read on request', async () => {
		await mountApp('/projects/folio')

		expect(body()).toContain('Recent activity')
		await click(named('Mark all seen'))

		expect(body()).toContain('Since your last visit')
		expect(window.localStorage.getItem('folio.seen.~/demo.folio')).toBeTruthy()
	})

	it('shows the plans, docs and waiting tickets', async () => {
		await mountApp('/projects/folio')

		expect(body()).toContain('Make the work legible')
		expect(body()).toContain('Architecture')
		expect(body()).toContain('Record the answer')
		expect(body()).toContain('Search ranking ignores recency')
	})

	it('opens a doc from the recent docs', async () => {
		const { history } = await mountApp('/projects/folio')

		await click(named('Architecture'))

		expect(history.get()).toBe('/projects/folio/docs/architecture')
	})
})

describe('Activity', () => {
	it('lists entries of every kind with day groups', async () => {
		await mountApp('/projects/folio/activity')

		expect(heading()).toBe('Activity')
		expect(body()).toContain('Real maps in this workspace top out')
		expect(body()).toContain('Search repository landed, benchmarks pending')
		expect(body()).toContain('ADR-0001')
	})

	it('filters the feed by kind', async () => {
		await mountApp('/projects/folio/activity')

		await click(named('Logs'))

		expect(body()).toContain('Real maps in this workspace top out')
		expect(body()).not.toContain('Search repository landed')
		expect(body()).not.toContain('ADR-0001')
	})

	it('filters by ticket', async () => {
		await mountApp('/projects/folio/activity')
		const select = document.querySelector<HTMLSelectElement>('select[aria-label="Ticket"]')!

		select.value = 'how-dense-does-the-graph-get'
		select.dispatchEvent(new Event('change', { bubbles: true }))
		await settle()

		expect(body()).toContain('Real maps in this workspace top out')
		expect(body()).not.toContain('Search repository landed')
	})

	it('expands a row and opens its permalink', async () => {
		const { history } = await mountApp('/projects/folio/activity')
		const row = named('Architecture')
		expect(row?.getAttribute('aria-expanded')).toBe('false')
		expect(body()).not.toContain('Two rules keep it honest')

		await click(row)

		expect(named('Architecture')?.getAttribute('aria-expanded')).toBe('true')
		expect(body()).toContain('Two rules keep it honest')
		expect(history.get()).toBe('/projects/folio/activity')

		await click(named('Open permalink'))

		expect(history.get()).toBe('/projects/folio/docs/architecture')
	})

	it('collapses an open row', async () => {
		await mountApp('/projects/folio/activity')

		await click(named('Architecture'))
		await click(named('Architecture'))

		expect(named('Open permalink')).toBeUndefined()
	})

	it('copies a folio link to the record', async () => {
		await mountApp('/projects/folio/activity')
		const writeText = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue(undefined)

		await click(named('Architecture'))
		await click(named('Copy link'))

		expect(writeText).toHaveBeenLastCalledWith('folio://projects/folio/docs/architecture')
		expect(named('Copied')).toBeDefined()
	})

	it('holds new records behind a pill until it is pressed', async () => {
		const entries = createFixtureEntries()
		await mountApp('/projects/folio/activity', { entries })
		await entries.create('folio', {
			kind: 'log',
			title: '',
			body: 'An agent wrote this.',
			ticket: 'how-dense-does-the-graph-get',
		})

		window.dispatchEvent(new Event('focus'))
		await settle()

		expect(body()).not.toContain('An agent wrote this.')
		await click(named('1 new'))

		expect(body()).toContain('An agent wrote this.')
		expect(named('1 new')).toBeUndefined()
	})

	it('writes a log on a ticket and shows it without the pill', async () => {
		await mountApp('/projects/folio/activity')

		await click(named('Write log'))
		await click(named('Save log'))
		expect(text(document.querySelector('[role="alert"]'))).toBe('A log needs a ticket and some text.')

		const select = document.querySelector<HTMLSelectElement>('select[aria-label="Ticket for this log"]')!
		select.value = 'how-dense-does-the-graph-get'
		select.dispatchEvent(new Event('change', { bubbles: true }))
		await type(document.querySelector<HTMLTextAreaElement>('textarea[aria-label="Log"]'), 'Written by hand.')
		await click(named('Save log'))

		expect(body()).toContain('Written by hand.')
		expect(named('1 new')).toBeUndefined()
		expect(document.querySelector('form')).toBeNull()
	})
})

describe('Docs', () => {
	it('groups project docs and ticket docs', async () => {
		await mountApp('/projects/folio/docs')

		expect(heading()).toBe('Docs')
		expect(body()).toContain('Project docs')
		expect(body()).toContain('Architecture')
		expect(body()).toContain('Permissions')
		expect(body()).toContain('Under tickets')
		expect(body()).toContain('Tree expansion state')
	})

	it('filters docs with the search field', async () => {
		await mountApp('/projects/folio/docs')
		await type(document.querySelector<HTMLInputElement>('input[type="search"]'), 'permissions')

		expect(body()).toContain('Permissions')
		expect(body()).not.toContain('Architecture')
	})

	it('reads a doc with its outline', async () => {
		await mountApp('/projects/folio/docs/architecture')

		expect(heading()).toBe('Architecture')
		expect(body()).toContain('Ports and adapters')
		expect(body()).toContain('Two rules keep it honest')
		expect(body()).toContain('folio doc show architecture --project folio')
	})

	it('edits a doc body and shows the saved text', async () => {
		await mountApp('/projects/folio/docs/architecture')

		await click(named('Edit'))
		const editor = document.querySelector<HTMLTextAreaElement>('textarea')
		expect(editor).not.toBeNull()
		await type(editor as unknown as HTMLInputElement, '# Rewritten\n\nSaved by the app.')
		await click(named('Save'))

		expect(body()).toContain('Saved by the app.')
		expect(body()).not.toContain('Hexagonal.')
	})

	it('binds saves to the document being edited across detail route changes', async () => {
		const entries = createFixtureEntries()
		const save = vi.spyOn(entries, 'save')
		const { history } = await mountApp('/projects/folio/docs/architecture', { entries })
		await click(named('Edit'))
		await click(named('Save'))

		history.set({ value: '/projects/folio/docs/permissions' })
		await settle()
		expect(heading()).toBe('Permissions')
		await click(named('Edit'))
		await type(document.querySelector('textarea'), 'Updated permissions')
		await click(named('Save'))
		expect(save.mock.lastCall).toEqual(['folio', 'doc-permissions', 'Updated permissions'])

		history.set({ value: '/projects/folio/docs/architecture' })
		await settle()
		expect(body()).toContain('Hexagonal.')
		expect(body()).not.toContain('Updated permissions')
	})

	it('preserves the next document and its draft when a previous save finishes', async () => {
		const entries = createFixtureEntries()
		let finish!: () => void
		const delay = new Promise<void>(resolve => {
			finish = resolve
		})
		const save: typeof entries.save = async (...args) => {
			await delay
			return entries.save(...args)
		}
		const { history } = await mountApp('/projects/folio/docs/architecture', { entries: { ...entries, save } })
		await click(named('Edit'))
		await type(document.querySelector('textarea'), 'Updated architecture')
		await click(named('Save'))
		history.set({ value: '/projects/folio/docs/permissions' })
		await settle()
		await click(named('Edit'))
		await type(document.querySelector('textarea'), 'Permissions draft')
		finish()
		await settle()
		expect(document.querySelector('textarea')?.value).toBe('Permissions draft')

		history.set({ value: '/projects/folio/docs/architecture' })
		await settle()
		expect(body()).toContain('Updated architecture')
	})

	it('formats the doc body from the toolbar', async () => {
		await mountApp('/projects/folio/docs/architecture')

		await click(named('Edit'))
		const editor = document.querySelector<HTMLTextAreaElement>('textarea')!
		await type(editor as unknown as HTMLInputElement, '')

		await click(named('Heading'))

		expect(editor.value.startsWith('## ')).toBe(true)
	})

	it('inserts a block from the slash menu', async () => {
		await mountApp('/projects/folio/docs/architecture')

		await click(named('Edit'))
		const editor = document.querySelector<HTMLTextAreaElement>('textarea')!
		await type(editor as unknown as HTMLInputElement, '/')

		expect(document.querySelector('[role="menu"]')).not.toBeNull()
		await click(named('Code block'))

		expect(editor.value).toContain('```')
		expect(document.querySelector('[role="menu"]')).toBeNull()
	})

	it('creates a doc and opens it', async () => {
		const { history } = await mountApp('/projects/folio/docs')

		await click(named('New doc'))
		await type(document.querySelector<HTMLInputElement>('#new-entry-title')!, 'Runbook')
		await type(document.querySelector<HTMLTextAreaElement>('#new-entry-body')!, 'Restart the worker.')
		await click(named('Create'))
		await settle()

		expect(history.get()).toBe('/projects/folio/docs/runbook')
		expect(body()).toContain('Runbook')
		expect(body()).toContain('Restart the worker.')
	})

	it('explains a doc that does not exist', async () => {
		await mountApp('/projects/folio/docs/missing')

		expect(body()).toContain('This doc no longer exists')
		expect(linkTo('/projects/folio/docs')).toBeTruthy()
	})
})

describe('Log permalink', () => {
	it('shows the log, its ticket and the older record', async () => {
		await mountApp('/projects/folio/logs/log-real-maps')

		expect(body()).toContain('Real maps in this workspace top out')
		expect(body()).toContain('How dense does the graph get')
		expect(body()).toContain('Older on this ticket')
		expect(body()).toContain('Generated maps at 10, 50 and 200 children')
	})

	it('explains a missing record', async () => {
		await mountApp('/projects/folio/logs/missing')

		expect(body()).toContain('This record no longer exists')
	})
})

describe('Journal', () => {
	it('filters by tag', async () => {
		await mountApp('/projects/folio/journal')
		const select = document.querySelector<HTMLSelectElement>('select[aria-label="Tag"]')!

		select.value = 'search'
		select.dispatchEvent(new Event('change', { bubbles: true }))
		await settle()

		expect(body()).toContain('Search repository landed')
		expect(body()).not.toContain('Chose SQLite FTS5')
	})

	it('creates an entry and opens it', async () => {
		const { history } = await mountApp('/projects/folio/journal')

		await click(named('New entry'))
		await type(document.querySelector<HTMLInputElement>('#new-entry-title')!, 'Week notes')
		await type(document.querySelector<HTMLTextAreaElement>('#new-entry-body')!, 'Shipped the P0 fixes.')
		await click(named('Create'))
		await settle()

		expect(history.get()).toBe('/projects/folio/journal/week-notes')
		expect(body()).toContain('Shipped the P0 fixes.')
	})

	it('loads journal entries independently of the feedback port', async () => {
		const feedback = createFixtureFeedback()
		const list = vi.fn<typeof feedback.list>(async () => err('unavailable'))
		await mountApp('/projects/folio/journal', { feedback: { ...feedback, list } })
		expect(body()).toContain('Search repository landed')
		expect(list).not.toHaveBeenCalled()
	})

	it('lists journal entries', async () => {
		await mountApp('/projects/folio/journal')

		expect(heading()).toBe('Journal')
		expect(body()).toContain('Search repository landed, benchmarks pending')
		expect(body()).toContain('Chose SQLite FTS5 over a separate search service')
	})

	it('reads an entry with the journal shell', async () => {
		await mountApp('/projects/folio/journal/search-repository-landed')

		expect(heading()).toBe('Search repository landed, benchmarks pending')
		expect(body()).toContain('journal entry')
	})
})

describe('Plans', () => {
	it('lists the plans under the project', async () => {
		await mountApp('/projects/folio/plans')

		expect(heading()).toBe('Plans')
		expect(body()).toContain('Under the project')
		expect(body()).toContain('Make the work legible')
		expect(body()).toContain('Search repository')
	})

	it('shows the goal and the steps of a plan', async () => {
		await mountApp('/projects/folio/plans/search-repository')

		expect(body()).toContain('Goal')
		expect(body()).toContain('Steps')
		expect(body()).toContain('Search ranking ignores recency')
		expect(body()).toContain('Activity on this plan')
	})

	it('opens a plan from the list', async () => {
		const { history } = await mountApp('/projects/folio/plans')

		await click(linkTo('/projects/folio/plans/search-repository'))

		expect(history.get()).toBe('/projects/folio/plans/search-repository')
	})
})

describe('Decisions', () => {
	it('groups decisions by status tab', async () => {
		await mountApp('/projects/folio/decisions')

		expect(heading()).toBe('Decisions')
		expect(body()).toContain('Accepted')
		expect(body()).toContain('Retired')
		expect(body()).toContain('Rejected')
		expect(body()).toContain('Search ranks titles over bodies')
	})

	it('reads an ADR with its options', async () => {
		await mountApp('/projects/folio/decisions/1')

		expect(body()).toContain('ADR-0001')
		expect(body()).toContain('Markdown is the only storage')
		expect(body()).toContain('Context')
		expect(body()).toContain('Options')
		expect(body()).toContain('markdown')
		expect(body()).toContain('chosen')
		expect(body()).toContain('v1 · demo')
		expect(body()).toContain('v2 · demo')
		expect(body()).toContain('current')
	})
})

describe('Feedback', () => {
	it('groups open feedback by page and filters by status', async () => {
		await mountApp('/projects/folio/feedback')

		expect(heading()).toBe('Feedback')
		expect(body()).toContain('The expansion state resets when I come back')
		expect(body()).toContain('/projects/folio/tickets')
		expect(body()).toContain('Thread')

		await click(named('Resolved'))

		expect(body()).toContain('The activity empty state says')
		expect(body()).not.toContain('The expansion state resets')
	})

	it('creates a ticket from an item', async () => {
		const { history } = await mountApp('/projects/folio/feedback')
		const row = [...document.querySelectorAll('main li')].find(item =>
			text(item).includes('The expansion state resets'),
		)!

		await click(named('Create ticket', row))
		await settle()

		expect(history.get()).toContain('/projects/folio/tickets/')
	})

	it('resolves an open item', async () => {
		await mountApp('/projects/folio/feedback')
		const row = [...document.querySelectorAll('main li')].find(item =>
			text(item).includes('The expansion state resets'),
		)!

		await click(named('Resolve', row))

		expect(body()).not.toContain('The expansion state resets')
		await click(named('Resolved'))
		expect(body()).toContain('The expansion state resets')
	})
})

describe('Knowledge', () => {
	it('lists the notes', async () => {
		await mountApp('/knowledge')

		expect(heading()).toBe('Knowledge')
		expect(body()).toContain('Stitch branch conflicts')
		expect(body()).toContain('Tree expansion state')
	})

	it('shows the structured bug fields of a note', async () => {
		await mountApp('/knowledge/stitch-branch-conflicts')

		expect(body()).toContain('Symptom')
		expect(body()).toContain('Errors')
		expect(body()).toContain('cannot stitch: snapshot mismatch')
		expect(body()).toContain('Cause')
		expect(body()).toContain('Fix')
	})
})
