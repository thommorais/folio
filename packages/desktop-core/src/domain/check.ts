const CHECK_RUN_STATUSES = ['running', 'passed', 'failed', 'lost'] as const
const CHECK_RESULT_STATUSES = ['pass', 'fail', 'running', 'pending', 'unfinished', 'skipped', 'not_configured'] as const

type CheckRunStatus = (typeof CHECK_RUN_STATUSES)[number]
type CheckResultStatus = (typeof CHECK_RESULT_STATUSES)[number]

type CheckResult = {
	readonly name: string
	readonly command: string
	readonly source: string
	readonly status: CheckResultStatus
	readonly output: string
	readonly durationMs?: number
}

type CheckRun = {
	readonly id: string
	readonly goal: string
	readonly repo: string
	readonly status: CheckRunStatus
	readonly startedAt: Date
	readonly finishedAt?: Date
	readonly checks?: readonly CheckResult[]
	readonly judgments?: readonly string[]
	readonly notConfigured?: readonly string[]
	readonly skipped?: readonly string[]
}

type WaitingReview = {
	readonly id: string
	readonly repo: string
	readonly dir: string
	readonly goal: string
	readonly at: Date
}

const failedRuns = (runs: readonly CheckRun[]): number => {
	const newest = new Map<string, CheckRun>()
	for (const run of runs) {
		if (run.status !== 'failed' && run.status !== 'passed') continue
		const known = newest.get(run.repo)
		if (known === undefined || known.startedAt < run.startedAt) newest.set(run.repo, run)
	}
	return [...newest.values()].filter(run => run.status === 'failed').length
}

export { CHECK_RESULT_STATUSES, CHECK_RUN_STATUSES, failedRuns }
export type { CheckResult, CheckResultStatus, CheckRun, CheckRunStatus, WaitingReview }
