import type { Project } from '@thom/desktop-core/domain/project'
import type { WorkspaceInfo } from '@thom/desktop-core/domain/workspace'
import type { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import type { Safe } from '@thom/safe-return'
import { assign, fromPromise, setup } from 'xstate'

type ShellData = {
	readonly workspace: WorkspaceInfo
	readonly projects: readonly Project[]
}

type ShellEvent =
	| { readonly type: 'RETRY' }
	| { readonly type: 'OPEN'; readonly path: string }
	| { readonly type: 'CREATE'; readonly name: string }
	| { readonly type: 'BACK' }
	| { readonly type: 'PROJECT_CHANGED'; readonly project: Project }

type CreateInput = {
	readonly path: string
	readonly name: string
}

type ShellContext = {
	readonly data?: ShellData
	readonly openError?: WorkspaceError
	readonly createError?: WorkspaceError
	readonly path?: string
	readonly name?: string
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
		create: fromPromise<Safe<ShellData, WorkspaceError>, CreateInput>(missing),
	},
	actions: {
		rememberPath: assign({ path: ({ event }) => (event.type === 'OPEN' ? event.path : undefined) }),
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
			on: { OPEN: { target: 'opening', actions: 'rememberPath' } },
		},
		missing: {
			on: {
				OPEN: [
					{ guard: ({ context }) => context.data !== undefined, target: 'switching', actions: 'rememberPath' },
					{ target: 'opening', actions: 'rememberPath' },
				],
				BACK: [
					{
						guard: ({ context }) => context.data !== undefined,
						target: 'ready',
						actions: assign({ openError: undefined, createError: undefined }),
					},
					{ target: 'closed', actions: assign({ openError: undefined, createError: undefined }) },
				],
				CREATE: { target: 'creating', actions: assign({ name: ({ event }) => event.name }) },
			},
		},
		creating: {
			invoke: {
				src: 'create',
				input: ({ context }) => ({ path: context.path ?? '', name: context.name ?? '' }),
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: assign({
							data: ({ event }) => (event.output.success ? event.output.data : undefined),
							createError: undefined,
						}),
					},
					{
						target: 'missing',
						actions: assign({ createError: ({ event }) => (event.output.success ? undefined : event.output.error) }),
					},
				],
				onError: { target: 'missing', actions: assign({ createError: 'unavailable' }) },
			},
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
						guard: ({ event }) => !event.output.success && event.output.error === 'no-workspace',
						target: 'missing',
						actions: assign({ openError: undefined, createError: undefined }),
					},
					{
						target: 'closed',
						actions: assign({ openError: ({ event }) => (event.output.success ? undefined : event.output.error) }),
					},
				],
				onError: { target: 'closed', actions: assign({ openError: 'unavailable' }) },
			},
		},
		switching: {
			invoke: {
				src: 'open',
				input: ({ context }) => context.path ?? '',
				onDone: [
					{
						guard: ({ event }) => event.output.success,
						target: 'ready',
						actions: assign({ data: ({ event }) => (event.output.success ? event.output.data : undefined) }),
					},
					{
						guard: ({ event }) => !event.output.success && event.output.error === 'no-workspace',
						target: 'missing',
						actions: assign({ createError: undefined }),
					},
					{
						target: 'ready',
						actions: assign({ openError: ({ event }) => (event.output.success ? undefined : event.output.error) }),
					},
				],
				onError: { target: 'ready', actions: assign({ openError: 'unavailable' }) },
			},
		},
		failed: { on: { RETRY: { target: 'loading' } } },
		ready: {
			on: {
				RETRY: { target: 'loading' },
				OPEN: { target: 'switching', actions: ['rememberPath', assign({ openError: undefined })] },
				PROJECT_CHANGED: {
					actions: assign({
						data: ({ context, event }) =>
							context.data && {
								...context.data,
								projects: context.data.projects
									.map(project => (project.slug === event.project.slug ? event.project : project))
									.filter(project => !project.archived),
							},
					}),
				},
			},
		},
	},
})

export { shellMachine }
export type { CreateInput, ShellData }
