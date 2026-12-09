import {
	buildTicketTree,
	type Ticket,
	type TicketRow,
	ticketAncestry,
	ticketSubtree,
	visibleTicketRows,
} from '@thom/desktop-core/domain/ticket'
import type { TicketsError } from '@thom/desktop-core/ports/tickets'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type LoadInput = {
	readonly project: string
	readonly includeArchived: boolean
}

type TicketsEvent =
	| { readonly type: 'RETRY' }
	| { readonly type: 'TOGGLE'; readonly id: string }
	| { readonly type: 'EXPAND'; readonly id: string }
	| { readonly type: 'COLLAPSE'; readonly id: string }
	| { readonly type: 'EXPAND_ALL' }
	| { readonly type: 'COLLAPSE_ALL' }
	| { readonly type: 'REVEAL'; readonly slug: string }
	| { readonly type: 'SET_ARCHIVED'; readonly shown: boolean }
	| { readonly type: 'SET_PROJECT'; readonly project: string }
	| { readonly type: 'FOCUS'; readonly slug: string }
	| { readonly type: 'UNFOCUS' }
	| { readonly type: 'UPDATE'; readonly ticket: Ticket }

type TicketsContext = {
	readonly project: string
	readonly includeArchived: boolean
	readonly expanded: ReadonlySet<string>
	readonly selected?: string
	readonly focus?: string
	readonly tickets?: readonly Ticket[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const idOf = (tickets: readonly Ticket[] | undefined, slug: string | undefined): string | undefined =>
	slug === undefined ? undefined : tickets?.find(ticket => ticket.slug === slug)?.id

const shownRows = (
	context: Pick<TicketsContext, 'tickets' | 'expanded' | 'focus'>,
	tree = buildTicketTree(context.tickets ?? []),
): readonly TicketRow[] => {
	const focusId = idOf(context.tickets, context.focus)
	const focused = focusId === undefined ? undefined : ticketSubtree(tree, focusId)
	return visibleTicketRows(focused ? [focused] : tree, context.expanded)
}

const focusContains = (tickets: readonly Ticket[], focus: string, slug: string): boolean => {
	const focusId = idOf(tickets, focus)
	const target = tickets.find(ticket => ticket.slug === slug)
	if (focusId === undefined || !target) return true
	return target.id === focusId || ticketAncestry(tickets, target.id).some(ticket => ticket.id === focusId)
}

const withFocus = (context: TicketsContext, expanded: ReadonlySet<string>): ReadonlySet<string> => {
	const focusId = idOf(context.tickets, context.focus)
	return focusId === undefined ? expanded : toggled(expanded, focusId, true)
}

const withAncestors = (context: TicketsContext, slug: string | undefined): ReadonlySet<string> => {
	const target = context.tickets?.find(ticket => ticket.slug === slug)
	if (!target || !context.tickets) return context.expanded
	const ancestors = ticketAncestry(context.tickets, target.id)
	if (ancestors.every(ticket => context.expanded.has(ticket.id))) return context.expanded
	return new Set([...context.expanded, ...ancestors.map(ticket => ticket.id)])
}

const toggled = (expanded: ReadonlySet<string>, id: string, open: boolean): ReadonlySet<string> => {
	const next = new Set(expanded)
	if (open) next.add(id)
	else next.delete(id)
	return next
}

const ticketsMachine = setup({
	types: {
		context: {} as TicketsContext,
		events: {} as TicketsEvent,
	},
	actors: {
		load: fromPromise<Safe<readonly Ticket[], TicketsError>, LoadInput>(missing),
	},
}).createMachine({
	id: 'tickets',
	initial: 'idle',
	context: { project: '', includeArchived: false, expanded: new Set() },
	on: {
		SET_PROJECT: {
			guard: ({ context, event }) => context.project !== event.project,
			target: '.loading',
			actions: assign({
				project: ({ event }) => event.project,
				expanded: () => new Set<string>(),
				focus: undefined,
				tickets: undefined,
			}),
		},
		SET_ARCHIVED: {
			target: '.loading',
			actions: assign({ includeArchived: ({ event }) => event.shown }),
		},
		REVEAL: {
			actions: assign({
				selected: ({ event }) => event.slug,
				expanded: ({ context, event }) => withAncestors(context, event.slug),
			}),
		},
		TOGGLE: {
			actions: assign({
				expanded: ({ context, event }) => toggled(context.expanded, event.id, !context.expanded.has(event.id)),
			}),
		},
		EXPAND: { actions: assign({ expanded: ({ context, event }) => toggled(context.expanded, event.id, true) }) },
		COLLAPSE: { actions: assign({ expanded: ({ context, event }) => toggled(context.expanded, event.id, false) }) },
		EXPAND_ALL: {
			actions: assign({
				expanded: ({ context }) =>
					new Set(
						(context.tickets ?? []).flatMap(ticket => (ticket.parentId ? [ticket.parentId] : [])),
					),
			}),
		},
		FOCUS: {
			guard: ({ context, event }) => context.focus !== event.slug,
			actions: [
				assign({ focus: ({ event }) => event.slug }),
				assign({ expanded: ({ context }) => withFocus(context, context.expanded) }),
			],
		},
		UNFOCUS: {
			guard: ({ context }) => context.focus !== undefined,
			actions: assign({
				expanded: ({ context }) => withAncestors(context, context.focus),
				focus: undefined,
			}),
		},
		COLLAPSE_ALL: { actions: assign({ expanded: () => new Set<string>() }) },
		UPDATE: {
			actions: assign({
				tickets: ({ context, event }) => {
					const hidden = event.ticket.archived && !context.includeArchived
					const tickets = context.tickets ?? []
					if (!tickets.some(item => item.id === event.ticket.id)) return hidden ? tickets : [...tickets, event.ticket]
					return tickets.flatMap(item => (item.id !== event.ticket.id ? [item] : hidden ? [] : [event.ticket]))
				},
			}),
		},
	},
	states: {
		idle: {},
		loading: {
			invoke: {
				src: 'load',
				input: ({ context }) => ({ project: context.project, includeArchived: context.includeArchived }),
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: [
							assign({ tickets: ({ event }) => (event.output.success ? event.output.data : undefined) }),
							assign({ expanded: ({ context }) => withFocus(context, withAncestors(context, context.selected)) }),
						],
					},
					{ target: 'failed' },
				],
				onError: { target: 'failed' },
			},
		},
		failed: { on: { RETRY: { target: 'loading' } } },
		ready: { on: { RETRY: { target: 'loading' } } },
	},
})

export { focusContains, shownRows, ticketsMachine }
export type { LoadInput, TicketsContext }
