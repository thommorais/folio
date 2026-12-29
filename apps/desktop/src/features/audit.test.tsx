import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureTickets } from '@thom/adapter-desktop-fixtures/tickets'
import { ok } from '@thom/safe-return'
import { describe, expect, it } from 'vitest'
import { mountApp, settle, text, useAppTests } from '_/test/render-app'

useAppTests()

const history = () => {
	const title = [...document.querySelectorAll('main aside h2')].find(element => text(element) === 'History')
	return text(title?.parentElement ?? null)
}
const body = () => text(document.querySelector('main'))

describe('audit fields', () => {
	it('shows the lifecycle of a closed ticket in the rail', async () => {
		await mountApp('/projects/folio/tickets/decide-what-the-view-shows')

		expect(history()).toContain('Created')
		expect(history()).toContain('Started')
		expect(history()).toContain('Closed')
		expect(history()).toContain('Updated')
		expect(history()).toContain('demo')
		expect(history()).not.toContain('Archived')
	})

	it('leaves out the times an open ticket does not have', async () => {
		await mountApp('/projects/folio/tickets/prototype-the-rail')

		expect(history()).toContain('Created')
		expect(history()).not.toContain('Started')
		expect(history()).not.toContain('Closed')
	})

	it('shows who archived a ticket', async () => {
		const tickets = createFixtureTickets()
		await tickets.edit('folio', 'decide-what-the-view-shows', { archived: true })

		await mountApp('/projects/folio/tickets/decide-what-the-view-shows', { tickets })

		expect(history()).toContain('Archived')
	})

	it('says who last updated a doc and marks it archived', async () => {
		const port = createFixtureEntries()
		const entries = {
			...port,
			list: async (project: string, query: Parameters<typeof port.list>[1]) => {
				const listed = await port.list(project, query)
				if (!listed.success) return listed
				return ok(
					listed.data.map(entry =>
						entry.slug === 'architecture' ? { ...entry, archived: true, archivedBy: 'bob' } : entry,
					),
				)
			},
		}

		await mountApp('/projects/folio/docs/architecture', { entries })
		await settle()

		expect(body()).toContain('by demo')
		expect(body()).toContain('archived')
	})

	it('marks an archived search result', async () => {
		const query = async () =>
			ok([
				{ id: 'd1', projectSlug: 'folio', slug: 'old', kind: 'doc' as const, title: 'Old notes', snippet: '', archived: true },
				{ id: 'd2', projectSlug: 'folio', slug: 'new', kind: 'doc' as const, title: 'New notes', snippet: '' },
			])

		await mountApp('/search?q=notes', { search: { query } })
		await new Promise(resolve => setTimeout(resolve, 200))
		await settle()

		const rows = [...document.querySelectorAll('main li')].map(text)
		expect(rows.find(row => row.includes('Old notes'))).toContain('archived')
		expect(rows.find(row => row.includes('New notes'))).not.toContain('archived')
	})
})
