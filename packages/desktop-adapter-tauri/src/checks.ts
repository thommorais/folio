import type { CheckResult, CheckRun, WaitingReview } from '@thom/desktop-core/domain/check'
import { ChecksError, type ChecksPort } from '@thom/desktop-core/ports/checks'
import { err, ok } from '@thom/safe-return'
import { type CallFailure, call, type Invoke } from './invoke'

type VerifyCheckDto = {
	readonly name: string
	readonly command: string
	readonly source: string
	readonly status: CheckResult['status']
	readonly output: string
	readonly duration_ms: number | null
}

type VerifyRunDto = {
	readonly id: string
	readonly goal: string
	readonly repo: string
	readonly status: CheckRun['status']
	readonly started_at: string
	readonly finished_at: string | null
	readonly checks: readonly VerifyCheckDto[]
	readonly judgments: readonly string[]
	readonly not_configured: readonly string[]
	readonly skipped: readonly string[]
}

type WaitingReviewDto = Omit<WaitingReview, 'at'> & { readonly at: string }

type Listen = (event: string, handler: () => void) => Promise<() => void>

const toCheckResult = (dto: VerifyCheckDto): CheckResult => ({
	name: dto.name,
	command: dto.command,
	source: dto.source,
	status: dto.status,
	output: dto.output,
	...(dto.duration_ms === null ? {} : { durationMs: dto.duration_ms }),
})

const toCheckRun = (dto: VerifyRunDto): CheckRun => ({
	id: dto.id,
	goal: dto.goal,
	repo: dto.repo,
	status: dto.status,
	startedAt: new Date(dto.started_at),
	...(dto.finished_at === null ? {} : { finishedAt: new Date(dto.finished_at) }),
	checks: dto.checks.map(toCheckResult),
	judgments: dto.judgments,
	notConfigured: dto.not_configured,
	skipped: dto.skipped,
})

const toChecksError = (_failure: CallFailure): ChecksError => ChecksError.Unavailable

const createTauriChecks = (invoke: Invoke, listen?: Listen): ChecksPort => ({
	list: async () => {
		const result = await call<VerifyRunDto[]>(invoke, 'list_runs')
		return result.success ? ok(result.data.map(toCheckRun)) : err(toChecksError(result.error))
	},
	reviews: async () => {
		const result = await call<WaitingReviewDto[]>(invoke, 'waiting_reviews')
		return result.success
			? ok(result.data.map(review => ({ ...review, at: new Date(review.at) })))
			: err(toChecksError(result.error))
	},
	watch: changed => {
		let stopped = false
		let unlisten: (() => void) | undefined
		void listen?.('checks-changed', changed).then(stop => {
			if (stopped) stop()
			else unlisten = stop
		})
		return () => {
			stopped = true
			unlisten?.()
		}
	},
	available: async () => {
		const result = await call<boolean>(invoke, 'verify_available')
		return result.success ? ok(result.data) : err(toChecksError(result.error))
	},
	run: async () => {
		const result = await call<VerifyRunDto>(invoke, 'run_verify')
		return result.success ? ok(toCheckRun(result.data)) : err(toChecksError(result.error))
	},
})

export { createTauriChecks, toCheckRun }
export type { Listen, VerifyRunDto }
