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

	it('keeps an edit for the next read', async () => {
		const tickets = createFixtureTickets()

		await tickets.edit('folio', 'plan-the-graph-view', { title: 'Plan the map', priority: 'low' })
		const result = await tickets.get('folio', 'plan-the-graph-view')

		expect(result.success && [result.data.title, result.data.priority]).toEqual(['Plan the map', 'low'])
	})

	it('hides an archived ticket from the default list', async () => {
		const tickets = createFixtureTickets()

		await tickets.edit('folio', 'plan-the-graph-view', { archived: true })
		const result = await tickets.list('folio', { includeArchived: false })

		expect(result.success && result.data.some(ticket => ticket.slug === 'plan-the-graph-view')).toBe(false)
	})

	it('refuses an empty title', async () => {
		expect(await createFixtureTickets().edit('folio', 'plan-the-graph-view', { title: '  ' })).toEqual({
			success: false,
			error: TicketsError.Invalid,
		})
	})

	it('changes the status but never reopens a cancelled ticket', async () => {
		const tickets = createFixtureTickets()

		const done = await tickets.setStatus('folio', 'plan-the-graph-view', 'cancelled')
		const reopened = await tickets.setStatus('folio', 'plan-the-graph-view', 'open')

		expect(done.success && done.data.status).toBe('cancelled')
		expect(reopened).toEqual({ success: false, error: TicketsError.Conflict })
	})
})
