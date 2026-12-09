import type { CheckResult, CheckRun } from '@thom/desktop-core/domain/check'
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

const createTauriChecks = (invoke: Invoke): ChecksPort => ({
	list: async () => {
		const result = await call<VerifyRunDto | null>(invoke, 'last_verify')
		if (!result.success) return err(toChecksError(result.error))
		return ok(result.data === null ? [] : [toCheckRun(result.data)])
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
export type { VerifyRunDto }
