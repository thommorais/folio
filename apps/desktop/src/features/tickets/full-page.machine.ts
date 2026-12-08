import type { Entry } from '@thom/desktop-core/domain/entry'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type FullData = {
	readonly ticket: Ticket
	readonly entries: readonly Entry[]
	readonly tickets: readonly Ticket[]
}

type FullInput = {
	readonly project: string
	readonly ticket: string
}

type FullContext = {
	readonly input?: FullInput
	readonly data?: FullData
}

type FullEvent = ({ readonly type: 'LOAD' } & FullInput) | { readonly type: 'RETRY' }

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const fullPageMachine = setup({
	types: {
		context: {} as FullContext,
		events: {} as FullEvent,
	},
	actors: {
		load: fromPromise<Safe<FullData, string>, FullInput>(missing),
	},
}).createMachine({
	id: 'ticketFull',
	initial: 'idle',
	context: {},
	on: {
		LOAD: {
			guard: ({ context, event }) => context.input?.project !== event.project || context.input.ticket !== event.ticket,
			target: '.loading',
			actions: assign({ input: ({ event }) => ({ project: event.project, ticket: event.ticket }) }),
		},
	},
	states: {
		idle: {},
		loading: {
			invoke: {
				src: 'load',
				input: ({ context }) => context.input ?? { project: '', ticket: '' },
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: assign({ data: ({ event }) => (event.output.success ? event.output.data : undefined) }),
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

export { fullPageMachine }
export type { FullData, FullInput }
