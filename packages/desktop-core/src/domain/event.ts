const TICKET_EVENT_KINDS = [
	'created',
	'status',
	'note',
	'updated',
	'resolved',
	'archived',
	'unarchived',
	'claim',
	'released',
] as const

type TicketEventKind = (typeof TICKET_EVENT_KINDS)[number]

type TicketEvent = {
	readonly id: string
	readonly projectId: string
	readonly ticketId: string
	readonly kind: TicketEventKind
	readonly from: string
	readonly to: string
	readonly actor: string
	readonly source: string
	readonly agent: string
	readonly at: Date
	readonly meta: Readonly<Record<string, string>>
}

const isStatusChange = (event: TicketEvent): boolean => event.kind === 'status' && event.from !== event.to

export { isStatusChange, TICKET_EVENT_KINDS }
export type { TicketEvent, TicketEventKind }
