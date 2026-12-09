import { EventsError, type EventsPort } from '@thom/desktop-core/ports/events'
import { err, ok } from '@thom/safe-return'
import { type TicketEventDto, toTicketEvent } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toEventsError = (failure: CallFailure): EventsError =>
	failure === 'not-found' ? EventsError.NotFound : EventsError.Unavailable

const createTauriEvents = (invoke: Invoke): EventsPort => ({
	forTicket: async (project, ticket) => {
		const result = await call<TicketEventDto[]>(invoke, 'list_ticket_events', { project, ticket })
		return result.success ? ok(result.data.map(toTicketEvent)) : err(toEventsError(result.error))
	},
})

export { createTauriEvents }
