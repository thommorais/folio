import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { describe, expect, it } from 'vitest'
import { createFixtureTickets } from './tickets'

describe('createFixtureTickets', () => {
	it('lists the tickets of one project without archived ones', async () => {
		const result = await createFixtureTickets().list('scenarios', { includeArchived: false })

		expect(result.success && result.data.map(ticket => ticket.slug)).toEqual(['ticket-with-a-handoff-note'])
	})

	it('reports a ticket that does not exist as not found', async () => {
		expect(await createFixtureTickets().get('folio', 'missing')).toEqual({
			success: false,
			error: TicketsError.NotFound,
		})
	})

	it('links every child to a parent in the same project', async () => {
		const result = await createFixtureTickets().list('folio', { includeArchived: true })
		const tickets = result.success ? result.data : []
		const ids = new Set(tickets.map(ticket => ticket.id))

		expect(tickets.filter(ticket => ticket.parentId && !ids.has(ticket.parentId))).toEqual([])
	})
})
