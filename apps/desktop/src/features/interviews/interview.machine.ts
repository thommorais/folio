import type { Interview } from '@thom/desktop-core/domain/interview'
import type { InterviewsError } from '@thom/desktop-core/ports/interviews'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type InterviewData = {
	readonly list: readonly Interview[]
	readonly current?: Interview
}

type InterviewInput = {
	readonly project: string
	readonly interview?: string
}

type InterviewContext = {
	readonly project?: string
	readonly interview?: string
	readonly data?: InterviewData
}

type InterviewEvent =
	| ({ readonly type: 'LOAD' } & InterviewInput)
	| { readonly type: 'RETRY' }
	| { readonly type: 'REPLACE'; readonly interview: Interview }

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const interviewMachine = setup({
	types: {
		context: {} as InterviewContext,
		events: {} as InterviewEvent,
	},
	actors: {
		load: fromPromise<Safe<InterviewData, InterviewsError>, InterviewInput>(missing),
	},
}).createMachine({
	id: 'interview',
	initial: 'idle',
	context: {},
	on: {
		LOAD: {
			guard: ({ context, event }) => context.project !== event.project || context.interview !== event.interview,
			target: '.loading',
			actions: assign({ project: ({ event }) => event.project, interview: ({ event }) => event.interview }),
		},
		REPLACE: {
			actions: assign({
				data: ({ context, event }) =>
					context.data
						? {
								...context.data,
								current: event.interview,
								list: context.data.list.map(item => (item.id === event.interview.id ? event.interview : item)),
							}
						: { list: [event.interview], current: event.interview },
			}),
		},
	},
	states: {
		idle: {},
		loading: {
			invoke: {
				src: 'load',
				input: ({ context }) => ({ project: context.project ?? '', interview: context.interview }),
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

export { interviewMachine }
export type { InterviewData, InterviewInput }
