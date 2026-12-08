import { err, ok } from '@thom/safe-return'
import { TicketsError, type TicketsPort } from '@thom/desktop-core/ports/tickets'
import { type TicketDto, toTicket } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toTicketsError = (failure: CallFailure): TicketsError =>
	failure === 'not-found'
		? TicketsError.NotFound
		: failure === 'invalid'
			? TicketsError.Invalid
			: failure === 'conflict'
				? TicketsError.Conflict
				: TicketsError.Unavailable

const createTauriTickets = (invoke: Invoke): TicketsPort => ({
	list: async (project, { includeArchived }) => {
		const result = await call<TicketDto[]>(invoke, 'list_tickets', { project, includeArchived })
		return result.success ? ok(result.data.map(toTicket)) : err(toTicketsError(result.error))
	},
	get: async (project, ticket) => {
		const result = await call<TicketDto>(invoke, 'show_ticket', { project, ticket })
		return result.success ? ok(toTicket(result.data)) : err(toTicketsError(result.error))
	},
	create: async (project, draft) => {
		const result = await call<TicketDto>(invoke, 'create_ticket', { project, draft })
		return result.success ? ok(toTicket(result.data)) : err(toTicketsError(result.error))
	},
	edit: async (project, ticket, edit) => {
		const result = await call<TicketDto>(invoke, 'edit_ticket', { project, ticket, edit })
		return result.success ? ok(toTicket(result.data)) : err(toTicketsError(result.error))
	},
	setStatus: async (project, ticket, status) => {
		const result = await call<TicketDto>(invoke, 'set_ticket_status', { project, ticket, status })
		return result.success ? ok(toTicket(result.data)) : err(toTicketsError(result.error))
	},
	resolve: async (project, ticket, answer, detail) => {
		const result = await call<TicketDto>(invoke, 'resolve_ticket', {
			project,
			ticket,
			answer,
			detail: detail ?? null,
		})
		return result.success ? ok(toTicket(result.data)) : err(toTicketsError(result.error))
	},
})

export { createTauriTickets }
