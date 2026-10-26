import { screen } from '@testing-library/react'
import { anIssue } from '@thom/folio-domain/test/records'
import { renderPage } from '@thom/folio-ui/test/render-page'
import { describe, expect, it } from 'vitest'
import { TicketBody } from './index'

const work = anIssue('work', { title: 'Make the work legible' })
const theMap = anIssue('map', { wayfinder: 'map', title: 'Plan the graph view', parentId: work.id })

describe('TicketBody', () => {
	it('links up to its parent above the title', async () => {
		renderPage(<TicketBody project='folio' ticket={theMap} />, { issues: [work, theMap] })

		const parent = await screen.findByRole('link', { name: 'Make the work legible' })
		const title = screen.getByRole('heading', { name: 'Plan the graph view' })

		expect(parent.compareDocumentPosition(title) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
	})

	it('links a top-level ticket up to the tickets list', async () => {
		renderPage(<TicketBody project='folio' ticket={work} />, { issues: [work] })

		expect(await screen.findByRole('link', { name: 'Tickets' })).toBeDefined()
	})
})
