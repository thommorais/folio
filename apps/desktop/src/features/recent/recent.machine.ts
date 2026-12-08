import type { RecentRecord } from '@thom/desktop-core/domain/activity'
import type { EntriesError } from '@thom/desktop-core/ports/entries'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type RecentContext = {
	readonly records?: readonly RecentRecord[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const recentMachine = setup({
	types: {
		context: {} as RecentContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<readonly RecentRecord[], EntriesError>>(missing),
	},
}).createMachine({
	id: 'recent',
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
						actions: assign({ records: ({ event }) => (event.output.success ? event.output.data : undefined) }),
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

export { recentMachine }
