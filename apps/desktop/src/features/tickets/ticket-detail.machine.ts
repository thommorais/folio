import type { Entry } from '@thom/desktop-core/domain/entry'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import type { TicketsError } from '@thom/desktop-core/ports/tickets'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type TicketDetail = {
	readonly ticket: Ticket
	readonly entries: readonly Entry[]
}

type DetailInput = {
	readonly project: string
	readonly ticket: string
}

type DetailContext = {
	readonly project?: string
	readonly ticket?: string
	readonly data?: TicketDetail
}

type DetailEvent = { readonly type: 'RETRY' } | ({ readonly type: 'SELECT' } & DetailInput)

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const ticketDetailMachine = setup({
	types: {
		context: {} as DetailContext,
		events: {} as DetailEvent,
	},
	actors: {
		load: fromPromise<Safe<TicketDetail, TicketsError>, DetailInput>(missing),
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
		gone: {},
		failed: { on: { RETRY: { target: 'loading' } } },
		ready: {},
	},
})

export { ticketDetailMachine }
export type { DetailInput, TicketDetail }
