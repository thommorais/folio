import { screen, within } from '@testing-library/react'
import { anIssue } from '@thom/folio-domain/test/records'
import { renderPage } from '@thom/folio-ui/test/render-page'
import { describe, expect, it } from 'vitest'
import { TicketBody } from './index'

const parent = anIssue('parent', { title: 'Ship auth' })

describe('TicketBody', () => {
	it('lists every child ticket, each linking to its own page', async () => {
		const first = anIssue('first', { parentId: parent.id, title: 'Add tokens' })
		const second = anIssue('second', { parentId: parent.id, title: 'Drop sessions', status: 'done' })
		const stray = anIssue('stray', { title: 'Unrelated' })

		renderPage(<TicketBody project='folio' ticket={parent} />, { issues: [parent, first, second, stray] })

		const section = (await screen.findByRole('heading', { name: 'Tickets' })).closest('section') as HTMLElement

		expect(within(section).getByRole('link', { name: /Add tokens/ }).getAttribute('href')).toBe('/acme/web/folio/tickets/first')
		expect(within(section).getByRole('link', { name: /Drop sessions/ })).toBeDefined()
		expect(within(section).queryByText('Unrelated')).toBeNull()
	})

	it('shows the note of the ticket', async () => {
		const noted = anIssue('noted', { title: 'Gate', note: 'Waiting on review', noteAt: new Date() })

		renderPage(<TicketBody project='folio' ticket={noted} />, { issues: [noted] })

		expect(await screen.findByText('Waiting on review')).toBeDefined()
	})

	it('shows no Tickets section for a ticket without children', async () => {
		renderPage(<TicketBody project='folio' ticket={parent} />, { issues: [parent] })

		await screen.findByRole('heading', { name: 'Ship auth' })

		expect(screen.queryByRole('heading', { name: 'Tickets' })).toBeNull()
	})
})
