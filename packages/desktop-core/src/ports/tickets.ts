import type { Safe } from '@thom/safe-return'
import type { Ticket } from '../domain/ticket'

const TicketsError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type TicketsError = (typeof TicketsError)[keyof typeof TicketsError]

type TicketListOptions = {
	readonly includeArchived: boolean
}

type TicketsPort = {
	readonly list: (project: string, options: TicketListOptions) => Promise<Safe<readonly Ticket[], TicketsError>>
	readonly get: (project: string, ticket: string) => Promise<Safe<Ticket, TicketsError>>
}

export { TicketsError }
export type { TicketListOptions, TicketsPort }
