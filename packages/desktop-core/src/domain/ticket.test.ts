import { describe, expect, it } from 'vitest'
import {
	buildTicketTree,
	childProgress,
	isDecisionTicket,
	isQuestionTicket,
	isTerminal,
	relationCandidates,
	relationEdits,
	type Ticket,
	ticketAncestry,
	ticketDescendants,
	ticketSiblings,
	ticketSubtree,
	ticketWindow,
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

describe('isDecisionTicket', () => {
	it('treats research, prototype, grilling and task tickets as decision tickets', () => {
		expect(
			(['research', 'prototype', 'grilling', 'task'] as const).map(wayfinder =>
				isDecisionTicket(ticket('a', { wayfinder })),
			),
		).toEqual([true, true, true, true])
	})

	it('does not treat a map or ordinary work as a decision ticket', () => {
		expect(isDecisionTicket(ticket('a', { wayfinder: 'map' }))).toBe(false)
		expect(isDecisionTicket(ticket('a'))).toBe(false)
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

describe('ticketSubtree', () => {
	it('finds a nested ticket with its descendants', () => {
		const node = ticketSubtree(buildTicketTree(tickets), 'graph')

		expect(node?.ticket.id).toBe('graph')
		expect(node?.children.map(child => child.ticket.id)).toEqual(['decide', 'dense', 'embed'])
	})

	it('finds nothing for an unknown ticket', () => {
		expect(ticketSubtree(buildTicketTree(tickets), 'nowhere')).toBeUndefined()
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

describe('ticketDescendants', () => {
	it('lists the whole subtree in depth-first order with depths', () => {
		expect(ticketDescendants(tickets, 'legible').map(row => `${row.depth}:${row.ticket.id}`)).toEqual([
			'1:graph',
			'2:decide',
			'2:dense',
			'2:embed',
			'1:rank',
		])
	})

	it('stops at a cycle', () => {
		const looped = [ticket('a'), ticket('b', { parentId: 'a' }), ticket('c', { parentId: 'b' })]

		expect(ticketDescendants([...looped, ticket('a', { parentId: 'c' })], 'a').map(row => row.ticket.id)).toEqual([
			'b',
			'c',
		])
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

describe('ticketWindow', () => {
	const list = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j'].map(id => ticket(id))
	const ids = (window: ReturnType<typeof ticketWindow>) => window.tickets.map(item => item.id)

	it('shows the whole list when it fits', () => {
		const window = ticketWindow(list.slice(0, 7), 'd', 3)

		expect(ids(window)).toEqual(['a', 'b', 'c', 'd', 'e', 'f', 'g'])
		expect([window.hiddenBefore, window.hiddenAfter]).toEqual([0, 0])
	})

	it('centres the window on the current ticket', () => {
		const window = ticketWindow(list, 'f', 3)

		expect(ids(window)).toEqual(['c', 'd', 'e', 'f', 'g', 'h', 'i'])
		expect([window.hiddenBefore, window.hiddenAfter]).toEqual([2, 1])
	})

	it('keeps the window full at the start and the end of the list', () => {
		expect(ids(ticketWindow(list, 'a', 3))).toEqual(['a', 'b', 'c', 'd', 'e', 'f', 'g'])
		expect(ticketWindow(list, 'a', 3).hiddenAfter).toBe(3)
		expect(ids(ticketWindow(list, 'j', 3))).toEqual(['d', 'e', 'f', 'g', 'h', 'i', 'j'])
		expect(ticketWindow(list, 'j', 3).hiddenBefore).toBe(3)
	})

	it('starts at the top when the current ticket is not in the list', () => {
		const window = ticketWindow(list, 'missing', 3)

		expect(ids(window)).toEqual(['a', 'b', 'c', 'd', 'e', 'f', 'g'])
		expect([window.hiddenBefore, window.hiddenAfter]).toEqual([0, 3])
	})
})

describe('relationEdits', () => {
	const current = ticket('current', { dependsOn: ['old'], relatedTo: ['near'] })
	const other = ticket('other')

	it('adds a ticket that the current one depends on', () => {
		expect(relationEdits(current, other, 'dependsOn', true)).toEqual([
			{ ticket: 'current', edit: { dependsOn: ['old', 'other'] } },
		])
	})

	it('writes a blocked ticket on the other side', () => {
		expect(relationEdits(current, other, 'blocks', true)).toEqual([
			{ ticket: 'other', edit: { dependsOn: ['current'] } },
		])
	})

	it('relates two tickets once', () => {
		expect(relationEdits(current, other, 'relatedTo', true)).toEqual([
			{ ticket: 'current', edit: { relatedTo: ['near', 'other'] } },
		])
		expect(relationEdits(current, ticket('other', { relatedTo: ['current'] }), 'relatedTo', true)).toEqual([])
	})

	it('removes a relation from each side that holds it', () => {
		const both = ticket('near', { relatedTo: ['current', 'far'] })

		expect(relationEdits(current, both, 'relatedTo', false)).toEqual([
			{ ticket: 'current', edit: { relatedTo: [] } },
			{ ticket: 'near', edit: { relatedTo: ['far'] } },
		])
		expect(relationEdits(current, ticket('old'), 'dependsOn', false)).toEqual([
			{ ticket: 'current', edit: { dependsOn: [] } },
		])
	})
})

describe('relationCandidates', () => {
	it('leaves out the ticket itself and the ones that are already linked', () => {
		const current = ticket('current', { dependsOn: ['one'], relatedTo: ['two'] })
		const list = [current, ticket('one'), ticket('two'), ticket('three', { dependsOn: ['current'] }), ticket('four')]
		const slugs = (kind: 'dependsOn' | 'blocks' | 'relatedTo') =>
			relationCandidates(list, current, kind).map(item => item.slug)

		expect(slugs('dependsOn')).toEqual(['two', 'four'])
		expect(slugs('blocks')).toEqual(['two', 'four'])
		expect(slugs('relatedTo')).toEqual(['one', 'three', 'four'])
	})
})

describe('isQuestionTicket', () => {
	it.each([
		['research', true],
		['prototype', true],
		['grilling', true],
		['task', false],
		['map', false],
		[undefined, false],
	] as const)('is %s: %s', (wayfinder, expected) => {
		expect(isQuestionTicket(ticket('a', wayfinder === undefined ? {} : { wayfinder }))).toBe(expected)
	})
})
