import type { Session, SessionDetail } from '@thom/desktop-core/domain/session'
import type { SessionsError } from '@thom/desktop-core/ports/sessions'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type SessionsData = {
	readonly sessions: readonly Session[]
	readonly detail: SessionDetail | undefined
}

type Target = {
	readonly project: string
	readonly session: string | undefined
}

type Context = {
	readonly target?: Target
	readonly data?: SessionsData
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const sessionsMachine = setup({
	types: {
		context: {} as Context,
		events: {} as ({ readonly type: 'LOAD' } & Target) | { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<SessionsData, SessionsError>, Target | undefined>(missing),
	},
}).createMachine({
	id: 'sessions',
	initial: 'idle',
	context: {},
	on: {
		LOAD: {
			target: '.loading',
			reenter: true,
			actions: assign(({ context, event }) => ({
				target: { project: event.project, session: event.session },
				data: context.target?.project === event.project ? context.data : undefined,
			})),
		},
	},
	states: {
		idle: {},
		loading: {
			invoke: {
				src: 'load',
				input: ({ context }) => context.target,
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

export { sessionsMachine }
export type { SessionsData, Target }
