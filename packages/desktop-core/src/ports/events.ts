import type { Safe } from '@thom/safe-return'
import type { TicketEvent } from '../domain/event'

const EventsError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type EventsError = (typeof EventsError)[keyof typeof EventsError]

type EventsPort = {
	readonly forTicket: (project: string, ticket: string) => Promise<Safe<readonly TicketEvent[], EventsError>>
}

export { EventsError }
export type { EventsPort }
