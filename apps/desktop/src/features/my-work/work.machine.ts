import type { Project } from '@thom/desktop-core/domain/project'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type WorkTicket = {
	readonly project: Project
	readonly ticket: Ticket
}

type WorkContext = {
	readonly items?: readonly WorkTicket[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const workMachine = setup({
	types: {
		context: {} as WorkContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<readonly WorkTicket[], string>>(missing),
	},
}).createMachine({
	id: 'myWork',
	initial: 'loading',
	context: {},
	states: {
		loading: {
			invoke: {
				src: 'load',
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: assign({ items: ({ event }) => (event.output.success ? event.output.data : undefined) }),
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

export { workMachine }
export type { WorkTicket }
