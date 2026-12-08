import { describe, expect, it, vi } from 'vitest'
import { createTauriChecks } from './checks'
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
	it('maps the last verify run from the cache', async () => {
		const result = await createTauriChecks(fakeInvoke({ last_verify: runDto() })).list()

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

	it('has no runs when the cache is empty', async () => {
		expect(await createTauriChecks(fakeInvoke({ last_verify: null })).list()).toEqual({
			success: true,
			data: [],
		})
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
