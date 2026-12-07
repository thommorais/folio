const CHECK_RUN_STATUSES = ['running', 'passed', 'failed', 'lost'] as const

type CheckRunStatus = (typeof CHECK_RUN_STATUSES)[number]

type CheckRun = {
	readonly id: string
	readonly goal: string
	readonly repo: string
	readonly status: CheckRunStatus
	readonly startedAt: Date
}

const failedRuns = (runs: readonly CheckRun[]): number => runs.filter(run => run.status === 'failed').length

export { CHECK_RUN_STATUSES, failedRuns }
export type { CheckRun, CheckRunStatus }
