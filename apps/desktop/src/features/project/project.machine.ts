import type { Decision } from '@thom/desktop-core/domain/decision'
import type { Entry } from '@thom/desktop-core/domain/entry'
import type { Feedback } from '@thom/desktop-core/domain/feedback'
import type { Plan } from '@thom/desktop-core/domain/plan'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type ProjectData = {
	readonly tickets: readonly Ticket[]
	readonly entries: readonly Entry[]
	readonly plans: readonly Plan[]
	readonly decisions: readonly Decision[]
	readonly feedback: readonly Feedback[]
}

type ProjectContext = {
	readonly project?: string
	readonly data?: ProjectData
}

type ProjectEvent =
	| { readonly type: 'LOAD'; readonly project: string }
	| { readonly type: 'RETRY' }
	| { readonly type: 'ENTRY_SAVED'; readonly project: string; readonly entry: Entry }
	| { readonly type: 'DECISION_SAVED'; readonly project: string; readonly decision: Decision }

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const projectMachine = setup({
	types: {
		context: {} as ProjectContext,
		events: {} as ProjectEvent,
	},
	actors: {
		load: fromPromise<Safe<ProjectData, string>, string>(missing),
	},
}).createMachine({
	id: 'project',
	initial: 'idle',
	context: {},
	on: {
		ENTRY_SAVED: {
			guard: ({ context, event }) => context.project === event.project,
			actions: assign({
				data: ({ context, event }) =>
					context.data && {
						...context.data,
						entries: context.data.entries.map(entry => (entry.id === event.entry.id ? event.entry : entry)),
					},
			}),
		},
		DECISION_SAVED: {
			guard: ({ context, event }) => context.project === event.project,
			actions: assign({
				data: ({ context, event }) =>
					context.data && {
						...context.data,
						decisions: context.data.decisions.map(decision =>
							decision.number === event.decision.number ? event.decision : decision,
						),
					},
			}),
		},
		LOAD: {
			guard: ({ context, event }) => context.project !== event.project || context.data === undefined,
			target: '.loading',
			actions: assign({ project: ({ event }) => event.project, data: undefined }),
		},
	},
	states: {
		idle: {},
		loading: {
			invoke: {
				src: 'load',
				input: ({ context }) => context.project ?? '',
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

export { projectMachine }
export type { ProjectData }
