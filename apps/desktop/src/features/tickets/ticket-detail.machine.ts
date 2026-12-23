import type { Decision } from '@thom/desktop-core/domain/decision'
import type { Entry } from '@thom/desktop-core/domain/entry'
import type { Interview } from '@thom/desktop-core/domain/interview'
import type { TicketEvent } from '@thom/desktop-core/domain/event'
import type { Plan } from '@thom/desktop-core/domain/plan'
import type { Ticket, TicketStatus } from '@thom/desktop-core/domain/ticket'
import type { TicketEdit, TicketsError } from '@thom/desktop-core/ports/tickets'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type TicketDetail = {
	readonly ticket: Ticket
	readonly entries: readonly Entry[]
	readonly plans: readonly Plan[]
	readonly decisions: readonly Decision[]
	readonly events: readonly TicketEvent[]
	readonly interviews: readonly Interview[]
}

type DetailInput = {
	readonly project: string
	readonly ticket: string
}

type TicketChange =
	| { readonly kind: 'edit'; readonly edit: TicketEdit }
	| { readonly kind: 'status'; readonly status: TicketStatus }

type SaveInput = DetailInput & {
	readonly change: TicketChange
}

type DetailContext = {
	readonly project?: string
	readonly ticket?: string
	readonly data?: TicketDetail
	readonly change?: TicketChange
	readonly saveError?: TicketsError
}

type DetailEvent =
	| { readonly type: 'RETRY' }
	| { readonly type: 'REFRESH' }
	| ({ readonly type: 'SELECT' } & DetailInput)
	| { readonly type: 'CHANGE'; readonly change: TicketChange }
	| { readonly type: 'REPLACE'; readonly ticket: Ticket }

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const ticketDetailMachine = setup({
	types: {
		context: {} as DetailContext,
		events: {} as DetailEvent,
	},
	actors: {
		load: fromPromise<Safe<TicketDetail, TicketsError>, DetailInput>(missing),
		save: fromPromise<Safe<Ticket, TicketsError>, SaveInput>(missing),
	},
	actions: {
		saved: () => {},
		change: assign({
			change: ({ context, event }) => (event.type === 'CHANGE' ? event.change : context.change),
			saveError: undefined,
		}),
		replace: assign({
			data: ({ context, event }) =>
				event.type === 'REPLACE' && context.data ? { ...context.data, ticket: event.ticket } : context.data,
		}),
	},
	guards: {
		sameTicket: ({ context, event }) => event.type === 'REPLACE' && context.data?.ticket.id === event.ticket.id,
	},
}).createMachine({
	id: 'ticketDetail',
	initial: 'idle',
	context: {},
	on: {
		SELECT: {
			guard: ({ context, event }) => context.project !== event.project || context.ticket !== event.ticket,
			target: '.loading',
			actions: assign({ project: ({ event }) => event.project, ticket: ({ event }) => event.ticket }),
		},
		REPLACE: {
			guard: 'sameTicket',
			actions: 'replace',
		},
	},
	states: {
		idle: {},
		loading: {
			invoke: {
				src: 'load',
				input: ({ context }) => ({ project: context.project ?? '', ticket: context.ticket ?? '' }),
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: assign({ data: ({ event }) => (event.output.success ? event.output.data : undefined) }),
					},
					{
						guard: ({ event }) => !event.output.success && event.output.error === 'not-found',
						target: 'gone',
						actions: assign({ data: undefined }),
					},
					{ target: 'failed' },
				],
				onError: { target: 'failed' },
			},
		},
		refreshing: {
			on: {
				CHANGE: { target: 'saving', actions: 'change' },
				REPLACE: { guard: 'sameTicket', target: 'refreshing', reenter: true, actions: 'replace' },
			},
			invoke: {
				src: 'load',
				input: ({ context }) => ({ project: context.project ?? '', ticket: context.ticket ?? '' }),
				onDone: [
					{
						guard: ({ event }) => !event.output.success && event.output.error === 'not-found',
						target: 'gone',
						actions: assign({ data: undefined }),
					},
					{
						target: 'ready',
						actions: assign({
							data: ({ context, event }) => (event.output.success ? event.output.data : context.data),
						}),
					},
				],
				onError: { target: 'ready' },
			},
		},
		gone: { on: { REFRESH: { target: 'loading' } } },
		failed: { on: { RETRY: { target: 'loading' }, REFRESH: { target: 'loading' } } },
		ready: {
			on: {
				CHANGE: { target: 'saving', actions: 'change' },
				REFRESH: { target: 'refreshing' },
			},
		},
		saving: {
			invoke: {
				src: 'save',
				input: ({ context }) => ({
					project: context.project ?? '',
					ticket: context.ticket ?? '',
					change: context.change ?? { kind: 'edit', edit: {} },
				}),
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: [
							assign({
								data: ({ context, event }) =>
									event.output.success && context.data ? { ...context.data, ticket: event.output.data } : context.data,
							}),
							'saved',
						],
					},
					{
						target: 'ready',
						actions: assign({ saveError: ({ event }) => (event.output.success ? undefined : event.output.error) }),
					},
				],
				onError: { target: 'ready', actions: assign({ saveError: 'unavailable' }) },
			},
		},
	},
})

export { ticketDetailMachine }
export type { DetailInput, SaveInput, TicketChange, TicketDetail }
