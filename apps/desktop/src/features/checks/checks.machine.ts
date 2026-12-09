import type { CheckRun } from '@thom/desktop-core/domain/check'
import type { ChecksError } from '@thom/desktop-core/ports/checks'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type ChecksContext = {
	readonly runs?: readonly CheckRun[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const checksMachine = setup({
	types: {
		context: {} as ChecksContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<readonly CheckRun[], ChecksError>>(missing),
	},
}).createMachine({
	id: 'checks',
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
						actions: assign({ runs: ({ event }) => (event.output.success ? event.output.data : undefined) }),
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

export { checksMachine }
