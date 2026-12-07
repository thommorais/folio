import {
	buildTicketTree,
	type Ticket,
	type TicketRow,
	ticketAncestry,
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

type TicketsContext = {
	readonly project: string
	readonly includeArchived: boolean
	readonly expanded: ReadonlySet<string>
	readonly selected?: string
	readonly tickets?: readonly Ticket[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const shownRows = (context: Pick<TicketsContext, 'tickets' | 'expanded'>): readonly TicketRow[] =>
	visibleTicketRows(buildTicketTree(context.tickets ?? []), context.expanded)

const withAncestors = (context: TicketsContext, slug: string | undefined): ReadonlySet<string> => {
	const target = context.tickets?.find(ticket => ticket.slug === slug)
	if (!target || !context.tickets) return context.expanded
	return new Set([...context.expanded, ...ticketAncestry(context.tickets, target.id).map(ticket => ticket.id)])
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
		COLLAPSE_ALL: { actions: assign({ expanded: () => new Set<string>() }) },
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
							assign({ expanded: ({ context }) => withAncestors(context, context.selected) }),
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

export { shownRows, ticketsMachine }
export type { LoadInput, TicketsContext }
