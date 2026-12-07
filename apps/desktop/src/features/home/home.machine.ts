import type { InboxItem, RecentRecord } from '@thom/desktop-core/domain/activity'
import type { Project, ProjectPulse } from '@thom/desktop-core/domain/project'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type ProjectSummary = {
	readonly project: Project
	readonly pulse: ProjectPulse
}

type HomeData = {
	readonly needsYou?: readonly InboxItem[]
	readonly projects: readonly ProjectSummary[]
	readonly recent: readonly RecentRecord[]
}

type HomeContext = {
	readonly data?: HomeData
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const homeMachine = setup({
	types: {
		context: {} as HomeContext,
		events: {} as { readonly type: 'RETRY' },
	},
	actors: {
		load: fromPromise<Safe<HomeData, string>>(missing),
	},
}).createMachine({
	id: 'home',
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

export { homeMachine }
export type { HomeData, ProjectSummary }
