import { screen } from '@testing-library/react'
import type { IssueId } from '_/core/domain/issue'
import { aCycle, anIssue } from '_/test/records'
import { renderPage } from '_/test/render-page'
import { describe, expect, it } from 'vitest'
import { TicketBody } from './index'

const work = anIssue('work', { title: 'Make the work legible' })
const theMap = anIssue('map', { wayfinder: 'map', title: 'Plan the graph view', parentId: work.id })

describe('TicketBody', () => {
	it('says which cycle a map plans', async () => {
		renderPage(<TicketBody project='folio' ticket={theMap} />, {
			issues: [work, theMap],
			cycles: [aCycle('c2', { ticketId: work.id, ordinal: 2, mapId: theMap.id })],
		})

		expect(await screen.findByText(/plans cycle 2/)).toBeDefined()
	})

	it('says nothing about a cycle when it plans none', async () => {
		renderPage(<TicketBody project='folio' ticket={{ ...theMap, id: 'loose' as IssueId }} />, {
			issues: [work, theMap],
		})

		expect(await screen.findByRole('link', { name: 'Make the work legible' })).toBeDefined()
		expect(screen.queryByText(/plans cycle/)).toBeNull()
	})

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
