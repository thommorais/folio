import type { TicketEvent } from '@thom/desktop-core/domain/event'
import type { EventsPort } from '@thom/desktop-core/ports/events'
import { ok } from '@thom/safe-return'
import { DEMO_TICKETS } from './tickets'

const eventOf = (
	ticketId: string,
	project: string,
	kind: TicketEvent['kind'],
	from: string,
	to: string,
	at: Date,
): TicketEvent => ({
	id: `${ticketId}:${kind}:${at.toISOString()}`,
	projectId: project,
	ticketId,
	kind,
	from,
	to,
	actor: 'demo',
	source: 'fixture',
	agent: '',
	at,
	meta: {},
})

const eventsFor = (project: string, reference: string): readonly TicketEvent[] => {
	const ticket = DEMO_TICKETS.find(item => item.projectId === project && item.slug === reference)
	if (!ticket) return []
	const events = [eventOf(ticket.id, ticket.projectId, 'created', '', 'open', ticket.createdAt)]
	if (ticket.updatedAt.getTime() !== ticket.createdAt.getTime()) {
		events.push(eventOf(ticket.id, ticket.projectId, 'updated', '', '', ticket.updatedAt))
	}
	return events.sort((left, right) => left.at.getTime() - right.at.getTime())
}

const createFixtureEvents = (): EventsPort => ({
	forTicket: async (project, ticket) => {
		const found = eventsFor(project, ticket)
		if (found.length > 0) return ok(found)
		const known = DEMO_TICKETS.some(item => item.projectId === project && item.slug === ticket)
		return known ? ok(found) : ok([eventOf(ticket, project, 'created', '', 'open', new Date())])
	},
})

export { createFixtureEvents }
