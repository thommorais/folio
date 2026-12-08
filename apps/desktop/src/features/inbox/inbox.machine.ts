import type { InboxItem } from '@thom/desktop-core/domain/activity'
import type { InboxError } from '@thom/desktop-core/ports/inbox'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type InboxContext = {
	readonly items?: readonly InboxItem[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const inboxMachine = setup({
	types: {
		context: {} as InboxContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<readonly InboxItem[], InboxError>>(missing),
	},
}).createMachine({
	id: 'inbox',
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

export { inboxMachine }
