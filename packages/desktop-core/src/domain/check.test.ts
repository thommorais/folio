import { describe, expect, it } from 'vitest'
import { type CheckResult, type CheckRun, createFinishedRuns, failedRuns, summarizeRun } from './check'

const run = (repo: string, status: CheckRun['status'], minute: number): CheckRun => ({
	id: `${repo}-${minute}`,
	goal: '',
	repo,
	status,
	startedAt: new Date(Date.UTC(2026, 11, 22, 12, minute)),
})

describe('failedRuns', () => {
	it('counts a repository by its newest finished run', () => {
		expect(failedRuns([run('a', 'passed', 3), run('a', 'failed', 2), run('a', 'failed', 1)])).toBe(0)
		expect(failedRuns([run('a', 'failed', 1), run('a', 'passed', 0), run('b', 'failed', 0)])).toBe(2)
	})

	it('keeps a failure while the next run is not finished', () => {
		expect(failedRuns([run('a', 'running', 3), run('a', 'lost', 2), run('a', 'failed', 1)])).toBe(1)
	})
})

describe('failedRuns with other outcomes', () => {
	it('counts an error and does not count an incomplete run', () => {
		expect(failedRuns([run('a', 'error', 1), run('b', 'incomplete', 1)])).toBe(1)
	})

	it('keeps a failure after a cancelled run', () => {
		expect(failedRuns([run('a', 'cancelled', 2), run('a', 'failed', 1)])).toBe(1)
	})
})

describe('createFinishedRuns', () => {
	it('returns a run once, when it ends', () => {
		const finished = createFinishedRuns()
		const ended = run('a', 'failed', 1)

		expect(finished([])).toEqual([])
		expect(finished([run('a', 'running', 1)])).toEqual([])
		expect(finished([ended])).toEqual([ended])
		expect(finished([ended])).toEqual([])
	})

	it('stays quiet about runs that ended before the first list', () => {
		const finished = createFinishedRuns()
		const old = run('a', 'passed', 1)
		const next = run('a', 'lost', 2)

		expect(finished([old])).toEqual([])
		expect(finished([next, old])).toEqual([next])
	})

	it('does not repeat a run after an older list arrives late', () => {
		const finished = createFinishedRuns()
		const ended = run('a', 'passed', 1)

		finished([])
		finished([ended])
		expect(finished([run('a', 'running', 1)])).toEqual([])
		expect(finished([ended])).toEqual([])
	})
})

describe('summarizeRun', () => {
	const check = (name: string, status: CheckResult['status']): CheckResult => ({
		name,
		status,
		command: '',
		source: '',
		output: '',
	})

	it('names the failed checks and counts the others', () => {
		const summary = summarizeRun({
			...run('a', 'failed', 1),
			checks: [check('types', 'pass'), check('web:test', 'fail'), check('lint', 'unfinished')],
			notConfigured: ['security'],
			skipped: ['ui (no server)'],
		})

		expect(summary).toEqual({ passed: 1, failed: ['web:test'], unfinished: 1, skipped: 1, notConfigured: 1 })
	})

	it('is empty for a run without checks', () => {
		expect(summarizeRun(run('a', 'passed', 1))).toEqual({
			passed: 0,
			failed: [],
			unfinished: 0,
			skipped: 0,
			notConfigured: 0,
		})
	})
})
