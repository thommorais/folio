const TICKET_STATUSES = ['open', 'in_progress', 'blocked', 'pending', 'done', 'cancelled'] as const
const PRIORITIES = ['low', 'medium', 'high'] as const
const WAYFINDERS = ['map', 'research', 'prototype', 'grilling', 'task'] as const
const SIZES = [1, 2, 3, 5, 8] as const

type TicketStatus = (typeof TICKET_STATUSES)[number]
type Priority = (typeof PRIORITIES)[number]
type Wayfinder = (typeof WAYFINDERS)[number]
type Size = (typeof SIZES)[number]

type Ticket = {
	readonly id: string
	readonly slug: string
	readonly projectId: string
	readonly title: string
	readonly body: string
	readonly status: TicketStatus
	readonly priority: Priority
	readonly size?: Size
	readonly parentId?: string
	readonly planId?: string
	readonly dependsOn: readonly string[]
	readonly relatedTo: readonly string[]
	readonly tags: readonly string[]
	readonly note: string
	readonly resolution: string
	readonly assignee: string
	readonly dueDate?: Date
	readonly wayfinder?: Wayfinder
	readonly archived: boolean
	readonly createdAt: Date
	readonly updatedAt: Date
}

type TicketNode = {
	readonly ticket: Ticket
	readonly children: readonly TicketNode[]
}

type Progress = {
	readonly done: number
	readonly total: number
}

type TicketRow = {
	readonly ticket: Ticket
	readonly depth: number
	readonly hasChildren: boolean
	readonly expanded: boolean
	readonly progress?: Progress
}

const isTerminal = (status: TicketStatus): boolean => status === 'done' || status === 'cancelled'

const buildTicketTree = (tickets: readonly Ticket[]): readonly TicketNode[] => {
	const known = new Set(tickets.map(ticket => ticket.id))
	const childrenOf = new Map<string | undefined, Ticket[]>()

	for (const ticket of tickets) {
		const parent = ticket.parentId && known.has(ticket.parentId) ? ticket.parentId : undefined
		childrenOf.set(parent, [...(childrenOf.get(parent) ?? []), ticket])
	}

	const grow = (parent: string | undefined, path: ReadonlySet<string>): readonly TicketNode[] =>
		(childrenOf.get(parent) ?? [])
			.filter(ticket => !path.has(ticket.id))
			.map(ticket => ({ ticket, children: grow(ticket.id, new Set([...path, ticket.id])) }))

	return grow(undefined, new Set())
}

const childProgress = (node: TicketNode): Progress | undefined => {
	if (node.children.length === 0) return undefined
	const counted = node.children.filter(child => child.ticket.status !== 'cancelled')

	return { done: counted.filter(child => child.ticket.status === 'done').length, total: counted.length }
}

const rowsOf = (node: TicketNode, depth: number, expanded: ReadonlySet<string>): readonly TicketRow[] => {
	const open = expanded.has(node.ticket.id) && node.children.length > 0
	const progress = childProgress(node)
	const row: TicketRow = {
		ticket: node.ticket,
		depth,
		hasChildren: node.children.length > 0,
		expanded: open,
		...(progress ? { progress } : {}),
	}

	return open ? [row, ...node.children.flatMap(child => rowsOf(child, depth + 1, expanded))] : [row]
}

const visibleTicketRows = (tree: readonly TicketNode[], expanded: ReadonlySet<string>): readonly TicketRow[] =>
	tree.flatMap(node => rowsOf(node, 0, expanded))

const ticketAncestry = (tickets: readonly Ticket[], id: string): readonly Ticket[] => {
	const byId = new Map(tickets.map(ticket => [ticket.id, ticket]))
	const ancestors: Ticket[] = []
	const seen = new Set([id])
	let parentId = byId.get(id)?.parentId

	while (parentId && !seen.has(parentId)) {
		const parent = byId.get(parentId)
		if (!parent) break
		seen.add(parentId)
		ancestors.unshift(parent)
		parentId = parent.parentId
	}

	return ancestors
}

const ticketSiblings = (tickets: readonly Ticket[], id: string): readonly Ticket[] => {
	const known = new Set(tickets.map(ticket => ticket.id))
	const parentOf = (ticket: Ticket) => (ticket.parentId && known.has(ticket.parentId) ? ticket.parentId : undefined)
	const target = tickets.find(ticket => ticket.id === id)
	if (!target) return []
	const parent = parentOf(target)

	return tickets.filter(ticket => parentOf(ticket) === parent)
}

export {
	buildTicketTree,
	childProgress,
	isTerminal,
	PRIORITIES,
	SIZES,
	TICKET_STATUSES,
	ticketAncestry,
	ticketSiblings,
	visibleTicketRows,
	WAYFINDERS,
}
export type { Priority, Progress, Size, Ticket, TicketNode, TicketRow, TicketStatus, Wayfinder }
