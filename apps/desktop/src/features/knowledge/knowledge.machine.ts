import type { Knowledge } from '@thom/desktop-core/domain/knowledge'
import type { KnowledgeError } from '@thom/desktop-core/ports/knowledge'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type KnowledgeContext = {
	readonly notes?: readonly Knowledge[]
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const knowledgeMachine = setup({
	types: {
		context: {} as KnowledgeContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<readonly Knowledge[], KnowledgeError>>(missing),
	},
}).createMachine({
	id: 'knowledge',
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
						actions: assign({ notes: ({ event }) => (event.output.success ? event.output.data : undefined) }),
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

export { knowledgeMachine }
