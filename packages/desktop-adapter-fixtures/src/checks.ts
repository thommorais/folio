import type { CheckRun, WaitingReview } from '@thom/desktop-core/domain/check'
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
	run('four', 'incomplete', 5),
	run('five', 'cancelled', 8),
	run('six', 'error', 12),
	run('seven', 'lost', 30),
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

const DEMO_WAITING_REVIEWS: readonly WaitingReview[] = [
	{
		id: 'rv_4f1c9a20',
		repo: 'folio',
		dir: '/work/folio',
		goal: 'Fixture review that waits for a decision',
		at: hoursBefore(0.5),
	},
]

const createFixtureChecks = (
	runs: readonly CheckRun[] = DEMO_CHECK_RUNS,
	reviews: readonly WaitingReview[] = DEMO_WAITING_REVIEWS,
): ChecksPort => {
	let current = runs
	const watchers = new Set<() => void>()

	return {
		list: async () => ok(current),
		reviews: async () => ok(reviews),
		watch: changed => {
			watchers.add(changed)
			return () => {
				watchers.delete(changed)
			}
		},
		available: async () => ok(true),
		run: async () => {
			current = [DEMO_VERIFY_RUN, ...current]
			for (const changed of watchers) changed()
			return ok(DEMO_VERIFY_RUN)
		},
	}
}

export { createFixtureChecks, DEMO_CHECK_RUNS, DEMO_VERIFY_RUN, DEMO_WAITING_REVIEWS }
