import { describe, expect, it } from 'vitest'
import { Check, Judgment, Run } from '../bindings/folio/desktop/internal/adapters/bridge/models'
import { createRunsAdapter } from './runs-adapter'

const wire = (over: Partial<Run> = {}): Run =>
	new Run({
		id: 'r1',
		repo: 'git@github.com:thom/folio.git',
		goal: 'g',
		startedAt: '2026-10-26T10:00:00Z',
		finishedAt: '2026-10-26T10:00:02Z',
		checks: [new Check({ name: 'test', package: 'pkgs/a', state: 'fail', exitCode: 1, durationMs: 1500 })],
		judgments: [new Judgment({ kind: 'risk', verdict: 'v', lines: ['a'] })],
		finished: true,
		failed: true,
		...over,
	})

describe('createRunsAdapter', () => {
	it('lists runs as domain runs', async () => {
		const runs = createRunsAdapter({ list: async () => [wire()], on: () => () => {} })

		const result = await runs.list()

		expect(result.success).toBe(true)
		if (!result.success) return
		const [run] = result.value
		expect(run?.startedAt).toEqual(new Date('2026-10-26T10:00:00Z'))
		expect(run?.finishedAt).toEqual(new Date('2026-10-26T10:00:02Z'))
		expect(run?.checks[0]).toMatchObject({ package: 'pkgs/a', state: 'fail', exitCode: 1, durationMs: 1500 })
		expect(run?.judgments[0]).toMatchObject({ kind: 'risk', lines: ['a'] })
	})

	it('leaves finishedAt and exitCode undefined when Go sends null', async () => {
		const runs = createRunsAdapter({
			list: async () => [wire({ finishedAt: null, checks: [new Check({ state: 'running' })] })],
			on: () => () => {},
		})

		const result = await runs.list()

		if (!result.success) throw result.error
		expect(result.value[0]?.finishedAt).toBeUndefined()
		expect(result.value[0]?.checks[0]?.exitCode).toBeUndefined()
	})

	it('reads an unknown check state as pending', async () => {
		const runs = createRunsAdapter({
			list: async () => [wire({ checks: [new Check({ state: 'queued' })] })],
			on: () => () => {},
		})

		const result = await runs.list()

		if (!result.success) throw result.error
		expect(result.value[0]?.checks[0]?.state).toBe('pending')
	})

	it('returns the reason Go gives when checks are not received', async () => {
		const runs = createRunsAdapter({
			list: () => Promise.reject(new Error('another folio desktop is listening')),
			on: () => () => {},
		})

		const result = await runs.list()

		expect(result).toEqual({ success: false, error: new Error('another folio desktop is listening') })
	})

	it('passes each change on as a domain run', () => {
		let emit: (run: Run) => void = () => {}
		const runs = createRunsAdapter({
			list: async () => [],
			on: listener => {
				emit = listener
				return () => {}
			},
		})
		const seen: string[] = []

		runs.subscribe(run => seen.push(`${run.id}:${run.startedAt.toISOString()}`))
		emit(wire())

		expect(seen).toEqual(['r1:2026-10-26T10:00:00.000Z'])
	})
})
