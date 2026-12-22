import type { Safe } from '@thom/safe-return'
import type { Priority, Size, Ticket, TicketStatus } from '../domain/ticket'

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
	readonly note?: string
	readonly archived?: boolean
	readonly assignee?: string
	readonly dueDate?: string
	readonly dependsOn?: readonly string[]
	readonly relatedTo?: readonly string[]
}

type TicketDraft = {
	readonly title: string
	readonly body: string
	readonly priority: Priority
	readonly size?: Size
	readonly parent?: string
	readonly tags?: readonly string[]
	readonly note?: string
	readonly plan?: string
	readonly assignee?: string
	readonly dueDate?: string
}

type TicketsPort = {
	readonly list: (project: string, options: TicketListOptions) => Promise<Safe<readonly Ticket[], TicketsError>>
	readonly get: (project: string, ticket: string) => Promise<Safe<Ticket, TicketsError>>
	readonly create: (project: string, draft: TicketDraft) => Promise<Safe<Ticket, TicketsError>>
	readonly edit: (project: string, ticket: string, edit: TicketEdit) => Promise<Safe<Ticket, TicketsError>>
	readonly setStatus: (project: string, ticket: string, status: TicketStatus) => Promise<Safe<Ticket, TicketsError>>
	readonly resolve: (
		project: string,
		ticket: string,
		answer: string,
		detail?: string,
	) => Promise<Safe<Ticket, TicketsError>>
}

export { TicketsError }
export type { TicketDraft, TicketEdit, TicketListOptions, TicketsPort }
