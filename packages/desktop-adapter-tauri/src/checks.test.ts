import { describe, expect, it, vi } from 'vitest'
import { createTauriChecks, type Listen } from './checks'
import type { Invoke } from './invoke'
import type { VerifyRunDto } from './checks'

const runDto = (overrides: Partial<VerifyRunDto> = {}): VerifyRunDto => ({
	id: 'vr_1',
	goal: 'folio',
	repo: 'folio',
	status: 'failed',
	started_at: '2026-12-05T14:00:00Z',
	finished_at: '2026-12-05T14:01:00Z',
	checks: [
		{
			name: 'test',
			command: 'make test',
			source: 'make',
			status: 'fail',
			output: 'boom',
			duration_ms: 1200,
		},
	],
	judgments: ['risky'],
	not_configured: ['lint'],
	skipped: [],
	...overrides,
})

const fakeInvoke = (responses: Record<string, unknown>): Invoke =>
	vi.fn(async (command: string) => {
		const response = responses[command]
		if (response instanceof Error) throw response.message
		return response
	}) as unknown as Invoke

describe('createTauriChecks', () => {
	it('maps the runs that the backend holds', async () => {
		const result = await createTauriChecks(fakeInvoke({ list_runs: [runDto()] })).list()

		expect(result).toMatchObject({
			success: true,
			data: [
				{
					id: 'vr_1',
					status: 'failed',
					checks: [{ name: 'test', status: 'fail', durationMs: 1200 }],
					judgments: ['risky'],
					notConfigured: ['lint'],
				},
			],
		})
	})

	it('has no runs when the backend holds none', async () => {
		expect(await createTauriChecks(fakeInvoke({ list_runs: [] })).list()).toEqual({
			success: true,
			data: [],
		})
	})

	it('maps the reviews that wait for the human', async () => {
		const review = { id: 'rv_1', repo: 'acme', dir: '/work/acme', goal: '', at: '2026-12-22T12:00:00Z' }

		expect(await createTauriChecks(fakeInvoke({ waiting_reviews: [review] })).reviews()).toEqual({
			success: true,
			data: [{ ...review, at: new Date('2026-12-22T12:00:00Z') }],
		})
	})

	it('calls the watcher on a backend change until it stops', async () => {
		const handlers = new Set<() => void>()
		const listen: Listen = vi.fn(async (_event, handler) => {
			handlers.add(handler)
			return () => handlers.delete(handler)
		})
		const changed = vi.fn()

		const stop = createTauriChecks(fakeInvoke({}), listen).watch(changed)
		await Promise.resolve()
		for (const handler of handlers) handler()
		expect(listen).toHaveBeenCalledWith('checks-changed', expect.any(Function))
		expect(changed).toHaveBeenCalledTimes(1)

		stop()
		expect(handlers.size).toBe(0)
	})

	it('stops a watcher that ends before the subscription is ready', async () => {
		const unlisten = vi.fn()
		const stop = createTauriChecks(fakeInvoke({}), async () => unlisten).watch(vi.fn())

		stop()
		await Promise.resolve()
		await Promise.resolve()

		expect(unlisten).toHaveBeenCalledTimes(1)
	})

	it('asks whether folio-verify is on PATH', async () => {
		const invoke = fakeInvoke({ verify_available: true })

		expect(await createTauriChecks(invoke).available()).toEqual({ success: true, data: true })
		expect(invoke).toHaveBeenCalledWith('verify_available', undefined)
	})

	it('runs verify and maps the report', async () => {
		const invoke = fakeInvoke({ run_verify: runDto({ status: 'passed', checks: [] }) })

		const result = await createTauriChecks(invoke).run()

		expect(invoke).toHaveBeenCalledWith('run_verify', undefined)
		expect(result.success && result.data.status).toBe('passed')
	})

	it('reports a failed invocation as unavailable', async () => {
		const result = await createTauriChecks(
			fakeInvoke({ run_verify: new Error('sync error: folio-verify is not on PATH') }),
		).run()

		expect(result).toEqual({ success: false, error: 'unavailable' })
	})
})
