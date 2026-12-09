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

const failedRuns = (runs: readonly CheckRun[]): number => runs.filter(run => run.status === 'failed').length

export { CHECK_RESULT_STATUSES, CHECK_RUN_STATUSES, failedRuns }
export type { CheckResult, CheckResultStatus, CheckRun, CheckRunStatus }
