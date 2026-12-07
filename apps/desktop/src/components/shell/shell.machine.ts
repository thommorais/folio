import type { Project } from '@thom/desktop-core/domain/project'
import type { WorkspaceInfo } from '@thom/desktop-core/domain/workspace'
import type { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type ShellData = {
	readonly workspace: WorkspaceInfo
	readonly projects: readonly Project[]
	readonly unread: number
	readonly failedChecks: number
}

type ShellEvent = { readonly type: 'RETRY' } | { readonly type: 'OPEN'; readonly path: string }

type ShellContext = {
	readonly data?: ShellData
	readonly openError?: WorkspaceError
	readonly path?: string
}

const missing = <T>(): Promise<T> => Promise.reject(new Error('actor not provided'))

const shellMachine = setup({
	types: {
		context: {} as ShellContext,
		events: {} as ShellEvent,
	},
	actors: {
		load: fromPromise<Safe<ShellData, WorkspaceError>>(missing),
		open: fromPromise<Safe<ShellData, WorkspaceError>, string>(missing),
	},
}).createMachine({
	id: 'shell',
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
					{ guard: ({ event }) => !event.output.success && event.output.error === 'not-open', target: 'closed' },
					{ target: 'failed' },
				],
				onError: { target: 'failed' },
			},
		},
		closed: {
			on: { OPEN: { target: 'opening', actions: assign({ path: ({ event }) => event.path }) } },
		},
		opening: {
			invoke: {
				src: 'open',
				input: ({ context }) => context.path ?? '',
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: assign({
							data: ({ event }) => (event.output.success ? event.output.data : undefined),
							openError: undefined,
						}),
					},
					{
						target: 'closed',
						actions: assign({ openError: ({ event }) => (event.output.success ? undefined : event.output.error) }),
					},
				],
				onError: { target: 'closed', actions: assign({ openError: 'unavailable' }) },
			},
		},
		failed: { on: { RETRY: { target: 'loading' } } },
		ready: { on: { RETRY: { target: 'loading' } } },
	},
})

export { shellMachine }
export type { ShellData }
