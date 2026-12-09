import type { InboxItem } from '@thom/desktop-core/domain/activity'
import type { InboxError } from '@thom/desktop-core/ports/inbox'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type InboxContext = {
	readonly items?: readonly InboxItem[]
	readonly readFailed?: boolean
}

type InboxEvent =
	| { readonly type: 'RETRY' }
	| { readonly type: 'MARK_READ'; readonly ids: readonly string[] }
	| { readonly type: 'READ_SAVED'; readonly ids: readonly string[] }
	| { readonly type: 'READ_FAILED' }

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const inboxMachine = setup({
	types: {
		context: {} as InboxContext,
		events: {} as InboxEvent,
	},
	actors: {
		load: fromPromise<Safe<readonly InboxItem[], InboxError>>(missing),
	},
	actions: { persist: () => {} },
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
		ready: {
			on: {
				RETRY: { target: 'loading' },
				MARK_READ: { actions: 'persist' },
				READ_FAILED: { actions: assign({ readFailed: true }) },
				READ_SAVED: {
					actions: assign({
						readFailed: false,
						items: ({ context, event }) => {
							const ids = new Set(event.ids)
							return context.items?.map(item => (ids.has(item.id) && item.unread ? { ...item, unread: false } : item))
						},
					}),
				},
			},
		},
	},
})

export { inboxMachine }
