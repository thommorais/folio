import { describe, expect, it } from 'vitest'
import { type CheckRun, failedRuns } from './check'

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
