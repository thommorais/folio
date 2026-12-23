import type { CheckRun, WaitingReview } from '@thom/desktop-core/domain/check'
import type { ChecksError } from '@thom/desktop-core/ports/checks'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type ChecksData = {
	readonly runs: readonly CheckRun[]
	readonly reviews: readonly WaitingReview[]
}

type ChecksContext = {
	readonly data?: ChecksData
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const checksMachine = setup({
	types: {
		context: {} as ChecksContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<ChecksData, ChecksError>>(missing),
	},
}).createMachine({
	id: 'checks',
	initial: 'loading',
	context: {},
	states: {
		loading: {
			on: { RETRY: { target: 'loading', reenter: true } },
			invoke: {
				src: 'load',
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

export { checksMachine }
