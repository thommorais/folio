const CHECK_STATES = ['pass', 'fail', 'running', 'pending', 'unfinished', 'skipped', 'not_configured'] as const

type CheckState = (typeof CHECK_STATES)[number]

type VerifyCheck = {
	readonly name: string
	readonly package: string
	readonly state: CheckState
	readonly command: string
	readonly source: string
	readonly exitCode: number | undefined
	readonly durationMs: number
	readonly output: string
	readonly scope: string
	readonly reason: string
}

type RunJudgment = {
	readonly kind: string
	readonly check: string
	readonly package: string
	readonly verdict: string
	readonly lines: readonly string[]
	readonly evidence: string
}

type VerifyRun = {
	readonly id: string
	readonly repo: string
	readonly path: string
	readonly goal: string
	readonly startedAt: Date
	readonly finishedAt: Date | undefined
	readonly checks: readonly VerifyCheck[]
	readonly judgments: readonly RunJudgment[]
	readonly finished: boolean
	readonly failed: boolean
	readonly lost: boolean
}

type RunOutcome = 'lost' | 'running' | 'failed' | 'passed'

const runOutcome = (run: VerifyRun): RunOutcome => {
	if (run.lost) return 'lost'
	if (!run.finished) return 'running'
	return run.failed ? 'failed' : 'passed'
}

const runTitle = (run: VerifyRun): string => run.goal || 'Verify run'

const lastSeparator = (text: string): number => Math.max(text.lastIndexOf(':'), text.lastIndexOf('/'))

const repoName = (url: string): string => {
	let repo = url.replace(/\.git$/, '')
	const name = lastSeparator(repo)
	if (name >= 0) {
		const owner = lastSeparator(repo.slice(0, name))
		if (owner >= 0) repo = repo.slice(owner + 1)
	}
	return repo
}

const runWhere = (run: VerifyRun): string => {
	const repo = repoName(run.repo)
	return run.path ? `${repo} · ${run.path}` : repo
}

const runDuration = (ms: number): string => (ms < 1000 ? `${ms}ms` : `${(ms / 1000).toFixed(1)}s`)

const stateLabel = (state: CheckState): string => state.replaceAll('_', ' ')

const checkCounts = (run: VerifyRun): string =>
	CHECK_STATES.map(state => [state, run.checks.filter(check => check.state === state).length] as const)
		.filter(([, count]) => count > 0)
		.map(([state, count]) => `${count} ${stateLabel(state)}`)
		.join(' · ')

const checkFacts = (check: VerifyCheck): readonly string[] => [
	...(check.durationMs > 0 ? [runDuration(check.durationMs)] : []),
	...(check.exitCode === undefined ? [] : [`exit ${check.exitCode}`]),
	...(check.scope === 'changed' ? ['changed files only'] : []),
]

const NOTICE: Record<Exclude<RunOutcome, 'running'>, string> = {
	lost: 'Verify run ended early',
	failed: 'Verify failed',
	passed: 'Verify passed',
}

const runNotice = (run: VerifyRun): string => {
	const outcome = runOutcome(run)
	return `${outcome === 'running' ? 'Verify running' : NOTICE[outcome]}: ${runTitle(run)}`
}

export { CHECK_STATES, checkCounts, checkFacts, repoName, runDuration, runNotice, runOutcome, runTitle, runWhere, stateLabel }
export type { CheckState, RunJudgment, RunOutcome, VerifyCheck, VerifyRun }
