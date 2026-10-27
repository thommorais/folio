import { act, cleanup, render, screen } from '@testing-library/react'
import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Outlet,
	RouterProvider,
} from '@tanstack/react-router'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { useRunNotices } from '@thom/folio-ui/app/use-runs'
import type { VerifyCheck, VerifyRun } from '@thom/folio-domain/core/domain/verify-run'
import type { RunsPort } from '@thom/folio-domain/core/ports/runs'
import { err, ok } from '@thom/folio-domain/lib/result'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { ChecksList } from './index'
import { CheckRun } from './run'

const toast = vi.hoisted(() => Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn() }))
vi.mock('@journ/bloom/toast', () => ({ Toast: { show: toast } }))
vi.mock('@thom/folio-ui/components/motion/stagger', () => ({
	StaggerItem: ({ children }: { readonly children: React.ReactNode }) => <>{children}</>,
}))

afterEach(() => {
	cleanup()
	vi.clearAllMocks()
})

const check = (over: Partial<VerifyCheck> = {}): VerifyCheck => ({
	name: 'test',
	package: '',
	state: 'pass',
	command: '',
	source: '',
	exitCode: undefined,
	durationMs: 0,
	output: '',
	scope: '',
	reason: '',
	...over,
})

const run = (over: Partial<VerifyRun> = {}): VerifyRun => ({
	id: 'r1',
	repo: 'git@github.com:thom/folio.git',
	path: '',
	goal: 'add login',
	startedAt: new Date('2026-10-26T10:00:00Z'),
	finishedAt: undefined,
	checks: [],
	judgments: [],
	finished: false,
	failed: false,
	lost: false,
	...over,
})

const runsOf = (initial: readonly VerifyRun[]) => {
	let current = initial
	const listeners = new Set<(run: VerifyRun) => void>()
	const port: RunsPort = {
		list: async () => ok(current),
		subscribe: changed => {
			listeners.add(changed)
			return () => listeners.delete(changed)
		},
	}
	const change = (next: readonly VerifyRun[], changed: VerifyRun) => {
		current = next
		for (const listener of listeners) listener(changed)
	}
	return { port, change }
}

const renderAt = (path: string, runs: RunsPort | undefined, extra?: React.ReactNode) => {
	const root = createRootRoute({ component: Outlet })
	const layout = createRoute({
		getParentRoute: () => root,
		id: '_authenticated',
		component: () => (
			<>
				{extra}
				<Outlet />
			</>
		),
	})
	const list = createRoute({ getParentRoute: () => layout, path: 'checks', component: ChecksList })
	const detail = createRoute({ getParentRoute: () => layout, path: 'checks/$run', component: CheckRun })
	const router = createRouter({
		routeTree: root.addChildren([layout.addChildren([list, detail])]),
		history: createMemoryHistory({ initialEntries: [path] }),
	})
	const container = { runs } as unknown as Container

	return render(
		<ContainerProvider container={container}>
			<RouterProvider router={router} />
		</ContainerProvider>,
	)
}

describe('ChecksList', () => {
	it('lists each run with its outcome, place and check counts', async () => {
		const { port } = runsOf([
			run({ checks: [check(), check({ name: 'lint', state: 'running' })] }),
			run({ id: 'r2', goal: '', finished: true, failed: true, checks: [check({ state: 'fail' })] }),
		])

		renderAt('/checks', port)

		expect(await screen.findByText('add login')).toBeTruthy()
		expect(screen.getByText('Running')).toBeTruthy()
		expect(screen.getByText('Verify run')).toBeTruthy()
		expect(screen.getByText('Failed')).toBeTruthy()
		expect(screen.getByText('1 pass · 1 running')).toBeTruthy()
		expect(screen.getAllByText('thom/folio')).toHaveLength(2)
	})

	it('shows the command to start a run when there are none', async () => {
		renderAt('/checks', runsOf([]).port)

		expect(await screen.findByText('No runs yet.')).toBeTruthy()
		expect(screen.getByText('folio-verify --goal "what you built"')).toBeTruthy()
	})

	it('says why checks are not received', async () => {
		renderAt('/checks', { list: async () => err(new Error('socket in use')), subscribe: () => () => {} })

		expect(await screen.findByText('Checks are not being received: socket in use')).toBeTruthy()
	})

	it('says checks belong to the desktop app when there is no runs port', async () => {
		renderAt('/checks', undefined)

		expect(await screen.findByText('Checks show in the desktop app.')).toBeTruthy()
	})

	it('reloads the list when a run changes', async () => {
		const { port, change } = runsOf([run()])
		renderAt('/checks', port)
		await screen.findByText('Running')

		const done = run({ finished: true })
		await act(async () => change([done], done))

		expect(await screen.findByText('Passed')).toBeTruthy()
		expect(screen.queryByText('Running')).toBeNull()
	})
})

describe('CheckRun', () => {
	it('shows the output of a failed check and hides it for a passing one', async () => {
		const { port } = runsOf([
			run({
				finished: true,
				failed: true,
				finishedAt: new Date('2026-10-26T10:00:02Z'),
				checks: [
					check({
						state: 'fail',
						command: 'pnpm test',
						source: 'package.json',
						exitCode: 1,
						durationMs: 1500,
						output: 'boom',
					}),
					check({ name: 'lint', output: 'quiet' }),
				],
			}),
		])

		renderAt('/checks/r1', port)

		expect(await screen.findByText('boom')).toBeTruthy()
		expect(screen.queryByText('quiet')).toBeNull()
		expect(screen.getByText('pnpm test')).toBeTruthy()
		expect(screen.getByText('1.5s · exit 1')).toBeTruthy()
		expect(screen.getByText(/· 2\.0s$/)).toBeTruthy()
	})

	it('shows each judgment, or says there is none', async () => {
		const { port } = runsOf([
			run({ judgments: [{ kind: 'risk', check: 'test', package: '', verdict: 'flaky', lines: [], evidence: 'a.ts:1' }] }),
			run({ id: 'r2' }),
		])

		renderAt('/checks/r1', port)
		expect(await screen.findByText('flaky')).toBeTruthy()
		expect(screen.getByText('a.ts:1')).toBeTruthy()
		cleanup()

		renderAt('/checks/r2', port)
		expect(await screen.findByText('No judgment in this run.')).toBeTruthy()
	})

	it('names the package of each check and judgment in a workspace run', async () => {
		const { port } = runsOf([
			run({
				checks: [check({ name: 'test', package: 'packages/ui' }), check({ name: 'lint' })],
				judgments: [{ kind: 'failure', check: 'test', package: 'packages/ui', verdict: 'v', lines: [], evidence: '' }],
			}),
		])

		renderAt('/checks/r1', port)

		expect(await screen.findAllByText('packages/ui')).toHaveLength(2)
		expect(screen.getAllByText('test')).toHaveLength(2)
	})

	it('says the run is gone once Go drops it', async () => {
		renderAt('/checks/old', runsOf([run()]).port)

		expect(await screen.findByText(/was deleted/)).toBeTruthy()
		expect(screen.getByText('← Checks')).toBeTruthy()
	})
})

describe('useRunNotices', () => {
	const Notices = () => {
		useRunNotices()
		return null
	}

	it('toasts once when a run ends, by outcome', async () => {
		const { port, change } = runsOf([])
		renderAt('/checks', port, <Notices />)
		await screen.findByText('No runs yet.')

		const passed = run({ finished: true })
		const failed = run({ id: 'r2', goal: 'g2', finished: true, failed: true })
		await act(async () => {
			change([run()], run())
			change([passed], passed)
			change([passed], passed)
			change([failed, passed], failed)
		})

		expect(toast.success.mock.calls).toEqual([['Verify passed: add login']])
		expect(toast.error.mock.calls).toEqual([['Verify failed: g2']])
	})
})
