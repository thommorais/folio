import type { VerifyRun } from './entry'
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
	readonly startedAt?: Date
	readonly closedAt?: Date
	readonly verify?: VerifyRun
	readonly updatedBy?: string
	readonly archivedAt?: Date
	readonly archivedBy?: string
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

const isDecisionTicket = (ticket: Ticket): boolean => ticket.wayfinder !== undefined && ticket.wayfinder !== 'map'

const QUESTION_KINDS: readonly (string | undefined)[] = ['research', 'prototype', 'grilling']

const isQuestionTicket = (ticket: Ticket): boolean => QUESTION_KINDS.includes(ticket.wayfinder)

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

type TicketDescendant = {
	readonly ticket: Ticket
	readonly depth: number
}

const ticketDescendants = (tickets: readonly Ticket[], id: string): readonly TicketDescendant[] => {
	const childrenOf = new Map<string, Ticket[]>()
	for (const ticket of tickets) {
		if (ticket.parentId === undefined) continue
		childrenOf.set(ticket.parentId, [...(childrenOf.get(ticket.parentId) ?? []), ticket])
	}

	const rows: TicketDescendant[] = []
	const walk = (parent: string, depth: number, seen: ReadonlySet<string>) => {
		for (const ticket of childrenOf.get(parent) ?? []) {
			if (seen.has(ticket.id)) continue
			rows.push({ ticket, depth })
			walk(ticket.id, depth + 1, new Set([...seen, ticket.id]))
		}
	}
	walk(id, 1, new Set([id]))

	return rows
}

const ticketSubtree = (tree: readonly TicketNode[], id: string): TicketNode | undefined => {
	for (const node of tree) {
		if (node.ticket.id === id) return node
		const found = ticketSubtree(node.children, id)
		if (found) return found
	}
	return undefined
}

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

type TicketWindow = {
	readonly tickets: readonly Ticket[]
	readonly hiddenBefore: number
	readonly hiddenAfter: number
}

const ticketWindow = (tickets: readonly Ticket[], currentId: string, radius: number): TicketWindow => {
	const size = radius * 2 + 1
	const index = Math.max(
		0,
		tickets.findIndex(ticket => ticket.id === currentId),
	)
	const start = Math.max(0, Math.min(index - radius, tickets.length - size))
	const end = Math.min(tickets.length, start + size)

	return { tickets: tickets.slice(start, end), hiddenBefore: start, hiddenAfter: tickets.length - end }
}

const RELATION_KINDS = ['dependsOn', 'blocks', 'relatedTo'] as const

type RelationKind = (typeof RELATION_KINDS)[number]

type RelationEdit = {
	readonly ticket: string
	readonly edit: { readonly dependsOn: readonly string[] } | { readonly relatedTo: readonly string[] }
}

const isRelated = (ticket: Ticket, other: Ticket, kind: RelationKind): boolean => {
	if (kind === 'dependsOn') return ticket.dependsOn.includes(other.id)
	if (kind === 'blocks') return other.dependsOn.includes(ticket.id)
	return ticket.relatedTo.includes(other.id) || other.relatedTo.includes(ticket.id)
}

const relationCandidates = (tickets: readonly Ticket[], ticket: Ticket, kind: RelationKind): readonly Ticket[] =>
	tickets.filter(other => {
		if (other.id === ticket.id || isRelated(ticket, other, kind)) return false
		return kind === 'relatedTo' || !(isRelated(ticket, other, 'dependsOn') || isRelated(ticket, other, 'blocks'))
	})

const dependencyEdit = (ticket: Ticket, on: Ticket, linked: boolean): RelationEdit => {
	const kept = ticket.dependsOn.filter(id => id !== on.id)
	return { ticket: ticket.slug, edit: { dependsOn: linked ? [...kept, on.id] : kept } }
}

const relationEdits = (ticket: Ticket, other: Ticket, kind: RelationKind, linked: boolean): readonly RelationEdit[] => {
	if (isRelated(ticket, other, kind) === linked) return []
	if (kind === 'dependsOn') return [dependencyEdit(ticket, other, linked)]
	if (kind === 'blocks') return [dependencyEdit(other, ticket, linked)]
	if (linked) return [{ ticket: ticket.slug, edit: { relatedTo: [...ticket.relatedTo, other.id] } }]
	return [[ticket, other] as const, [other, ticket] as const].flatMap(([holder, target]) =>
		holder.relatedTo.includes(target.id)
			? [{ ticket: holder.slug, edit: { relatedTo: holder.relatedTo.filter(id => id !== target.id) } }]
			: [],
	)
}

export {
	buildTicketTree,
	childProgress,
	isDecisionTicket,
	isQuestionTicket,
	isTerminal,
	PRIORITIES,
	RELATION_KINDS,
	relationCandidates,
	relationEdits,
	SIZES,
	TICKET_STATUSES,
	ticketAncestry,
	ticketDescendants,
	ticketSiblings,
	ticketSubtree,
	ticketWindow,
	visibleTicketRows,
	WAYFINDERS,
}
export type {
	Priority,
	Progress,
	RelationEdit,
	RelationKind,
	Size,
	Ticket,
	TicketDescendant,
	TicketNode,
	TicketRow,
	TicketStatus,
	TicketWindow,
	Wayfinder,
}
