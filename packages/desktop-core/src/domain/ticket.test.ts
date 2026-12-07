import { describe, expect, it } from 'vitest'
import {
	buildTicketTree,
	childProgress,
	isTerminal,
	type Ticket,
	ticketAncestry,
	ticketSiblings,
	visibleTicketRows,
} from './ticket'

const ticket = (id: string, overrides: Partial<Ticket> = {}): Ticket => ({
	id,
	slug: id,
	projectId: 'folio',
	title: id,
	body: '',
	status: 'open',
	priority: 'medium',
	dependsOn: [],
	relatedTo: [],
	tags: [],
	note: '',
	resolution: '',
	assignee: '',
	archived: false,
	createdAt: new Date('2026-12-01T10:00:00Z'),
	updatedAt: new Date('2026-12-01T10:00:00Z'),
	...overrides,
})

const tickets: readonly Ticket[] = [
	ticket('legible'),
	ticket('graph', { parentId: 'legible' }),
	ticket('decide', { parentId: 'graph', status: 'done' }),
	ticket('dense', { parentId: 'graph', status: 'in_progress' }),
	ticket('embed', { parentId: 'graph', status: 'cancelled' }),
	ticket('rank', { parentId: 'legible', status: 'done' }),
	ticket('search'),
]

describe('isTerminal', () => {
	it('treats done and cancelled as terminal', () => {
		expect(['done', 'cancelled'].every(status => isTerminal(status as Ticket['status']))).toBe(true)
		expect(isTerminal('blocked')).toBe(false)
	})
})

describe('buildTicketTree', () => {
	it('nests children under their parent and keeps the given order', () => {
		const tree = buildTicketTree(tickets)

		expect(tree.map(node => node.ticket.id)).toEqual(['legible', 'search'])
		expect(tree[0]?.children.map(node => node.ticket.id)).toEqual(['graph', 'rank'])
		expect(tree[0]?.children[0]?.children.map(node => node.ticket.id)).toEqual(['decide', 'dense', 'embed'])
	})

	it('shows a ticket whose parent is not loaded as a root', () => {
		const tree = buildTicketTree([ticket('orphan', { parentId: 'archived-parent' })])

		expect(tree.map(node => node.ticket.id)).toEqual(['orphan'])
	})
})

describe('childProgress', () => {
	it('counts done children against every child that is not cancelled', () => {
		const graph = buildTicketTree(tickets)[0]?.children[0]

		expect(graph && childProgress(graph)).toEqual({ done: 1, total: 2 })
	})

	it('has no progress for a ticket without children', () => {
		const search = buildTicketTree(tickets)[1]

		expect(search && childProgress(search)).toBeUndefined()
	})
})

describe('visibleTicketRows', () => {
	it('shows only roots when nothing is expanded', () => {
		const rows = visibleTicketRows(buildTicketTree(tickets), new Set())

		expect(rows.map(row => [row.ticket.id, row.depth, row.hasChildren, row.expanded])).toEqual([
			['legible', 0, true, false],
			['search', 0, false, false],
		])
	})

	it('shows the children of expanded tickets in depth-first order', () => {
		const rows = visibleTicketRows(buildTicketTree(tickets), new Set(['legible', 'graph']))

		expect(rows.map(row => `${row.depth}:${row.ticket.id}`)).toEqual([
			'0:legible',
			'1:graph',
			'2:decide',
			'2:dense',
			'2:embed',
			'1:rank',
			'0:search',
		])
		expect(rows[0]?.progress).toEqual({ done: 1, total: 2 })
	})
})

describe('ticketAncestry', () => {
	it('lists the ancestors from the root down', () => {
		expect(ticketAncestry(tickets, 'dense').map(item => item.id)).toEqual(['legible', 'graph'])
	})

	it('is empty for a root ticket', () => {
		expect(ticketAncestry(tickets, 'legible')).toEqual([])
	})

	it('stops at a cycle', () => {
		const looped = [ticket('a', { parentId: 'b' }), ticket('b', { parentId: 'a' })]

		expect(ticketAncestry(looped, 'a').map(item => item.id)).toEqual(['b'])
	})
})

describe('ticketSiblings', () => {
	it('lists every ticket under the same parent, the ticket included', () => {
		expect(ticketSiblings(tickets, 'dense').map(item => item.id)).toEqual(['decide', 'dense', 'embed'])
	})

	it('lists the other roots for a root ticket', () => {
		expect(ticketSiblings(tickets, 'search').map(item => item.id)).toEqual(['legible', 'search'])
	})
})
