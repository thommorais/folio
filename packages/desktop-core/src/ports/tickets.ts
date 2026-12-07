import type { Safe } from '@thom/safe-return'
import type { Priority, Ticket, TicketStatus } from '../domain/ticket'

const TicketsError = {
	NotFound: 'not-found',
	Invalid: 'invalid',
	Conflict: 'conflict',
	Unavailable: 'unavailable',
} as const

type TicketsError = (typeof TicketsError)[keyof typeof TicketsError]

type TicketListOptions = {
	readonly includeArchived: boolean
}

type TicketEdit = {
	readonly title?: string
	readonly priority?: Priority
	readonly archived?: boolean
}

type TicketsPort = {
	readonly list: (project: string, options: TicketListOptions) => Promise<Safe<readonly Ticket[], TicketsError>>
	readonly get: (project: string, ticket: string) => Promise<Safe<Ticket, TicketsError>>
	readonly edit: (project: string, ticket: string, edit: TicketEdit) => Promise<Safe<Ticket, TicketsError>>
	readonly setStatus: (project: string, ticket: string, status: TicketStatus) => Promise<Safe<Ticket, TicketsError>>
}

export { TicketsError }
export type { TicketEdit, TicketListOptions, TicketsPort }
