const CHECK_RUN_STATUSES = ['running', 'passed', 'failed', 'incomplete', 'cancelled', 'error', 'lost'] as const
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
		if (run.status === 'running' || run.status === 'cancelled' || run.status === 'lost') continue
		const known = newest.get(run.repo)
		if (known === undefined || known.startedAt < run.startedAt) newest.set(run.repo, run)
	}
	return [...newest.values()].filter(run => run.status === 'failed' || run.status === 'error').length
}

const createFinishedRuns = () => {
	let known: Set<string> | undefined

	return (runs: readonly CheckRun[]): readonly CheckRun[] => {
		const ended = runs.filter(run => run.status !== 'running')
		const fresh = known === undefined ? [] : ended.filter(run => !known?.has(run.id))
		known ??= new Set()
		for (const run of ended) known.add(run.id)
		return fresh
	}
}

type RunSummary = {
	readonly passed: number
	readonly failed: readonly string[]
	readonly unfinished: number
	readonly skipped: number
	readonly notConfigured: number
}

const summarizeRun = (run: CheckRun): RunSummary => {
	const checks = run.checks ?? []
	return {
		passed: checks.filter(check => check.status === 'pass').length,
		failed: checks.filter(check => check.status === 'fail').map(check => check.name),
		unfinished: checks.filter(check => check.status === 'unfinished').length,
		skipped: run.skipped?.length ?? 0,
		notConfigured: run.notConfigured?.length ?? 0,
	}
}

export { CHECK_RESULT_STATUSES, CHECK_RUN_STATUSES, createFinishedRuns, failedRuns, summarizeRun }
export type { CheckResult, CheckResultStatus, CheckRun, CheckRunStatus, RunSummary, WaitingReview }
