import type { CheckRun } from '@thom/desktop-core/domain/check'
import type { ChecksPort } from '@thom/desktop-core/ports/checks'
import { ok } from '@thom/safe-return'
import { hoursBefore } from './clock'

const run = (id: string, status: CheckRun['status'], hoursAgo: number): CheckRun => ({
	id,
	goal: `Fixture run ${id}`,
	repo: 'folio',
	status,
	startedAt: hoursBefore(hoursAgo),
})

const DEMO_CHECK_RUNS: readonly CheckRun[] = [
	run('one', 'failed', 1),
	run('two', 'running', 0.1),
	run('three', 'passed', 3),
	run('four', 'lost', 30),
]

const DEMO_VERIFY_RUN: CheckRun = {
	id: 'verify-demo',
	goal: 'folio',
	repo: 'folio',
	status: 'passed',
	startedAt: hoursBefore(0.01),
	finishedAt: hoursBefore(0),
	checks: [
		{ name: 'test', command: 'make test', source: 'make', status: 'pass', output: '', durationMs: 1200 },
		{ name: 'lint', command: 'make lint', source: 'make', status: 'pass', output: '', durationMs: 300 },
	],
	judgments: ['All measured checks passed.'],
	notConfigured: [],
	skipped: [],
}

const createFixtureChecks = (runs: readonly CheckRun[] = DEMO_CHECK_RUNS): ChecksPort => {
	let current = runs

	return {
		list: async () => ok(current),
		available: async () => ok(true),
		run: async () => {
			current = [DEMO_VERIFY_RUN, ...current]
			return ok(DEMO_VERIFY_RUN)
		},
	}
}

export { createFixtureChecks, DEMO_CHECK_RUNS, DEMO_VERIFY_RUN }
