import { err, ok } from '@thom/safe-return'
import { TicketsError, type TicketsPort } from '@thom/desktop-core/ports/tickets'
import { type TicketDto, toTicket } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toTicketsError = (failure: CallFailure): TicketsError =>
	failure === 'not-found' ? TicketsError.NotFound : TicketsError.Unavailable

const createTauriTickets = (invoke: Invoke): TicketsPort => ({
	list: async (project, { includeArchived }) => {
		const result = await call<TicketDto[]>(invoke, 'list_tickets', { project, includeArchived })
		return result.success ? ok(result.data.map(toTicket)) : err(toTicketsError(result.error))
	},
	get: async (project, ticket) => {
		const result = await call<TicketDto>(invoke, 'show_ticket', { project, ticket })
		return result.success ? ok(toTicket(result.data)) : err(toTicketsError(result.error))
	},
})

export { createTauriTickets }
