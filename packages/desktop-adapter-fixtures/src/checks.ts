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

const createFixtureChecks = (runs: readonly CheckRun[] = DEMO_CHECK_RUNS): ChecksPort => ({
	list: async () => ok(runs),
})

export { createFixtureChecks, DEMO_CHECK_RUNS }
