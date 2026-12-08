import { describe, expect, it } from 'vitest'
import { click, heading, linkTo, mountApp, named, text, type, useAppTests } from '_/test/render-app'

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

	it('opens a log permalink', async () => {
		const { history } = await mountApp('/projects/folio/activity')

		await click(linkTo('/projects/folio/logs/log-real-maps'))

		expect(history.get()).toBe('/projects/folio/logs/log-real-maps')
	})

	it('opens a doc row', async () => {
		const { history } = await mountApp('/projects/folio/activity')

		await click(named('Architecture'))

		expect(history.get()).toBe('/projects/folio/docs/architecture')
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
		expect(body()).toContain('folio doc get architecture --project folio')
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
