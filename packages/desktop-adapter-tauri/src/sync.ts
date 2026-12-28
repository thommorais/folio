import type { SyncReport, SyncStatus } from '@thom/desktop-core/domain/sync'
import { SyncError, type SyncPort } from '@thom/desktop-core/ports/sync'
import { err, ok } from '@thom/safe-return'
import { type CallFailure, call, type Invoke } from './invoke'

type SyncStatusDto = {
	readonly is_repo: boolean
	readonly branch: string | null
	readonly dirty: boolean
	readonly ahead: number
	readonly behind: number
	readonly conflicts: readonly string[]
}

type SyncReportDto = {
	readonly message: string
	readonly conflicts: readonly string[]
}

const toSyncError = (_failure: CallFailure): SyncError => SyncError.Unavailable

const toStatus = (dto: SyncStatusDto): SyncStatus => ({
	isRepo: dto.is_repo,
	...(dto.branch === null ? {} : { branch: dto.branch }),
	dirty: dto.dirty,
	ahead: dto.ahead,
	behind: dto.behind,
	conflicts: dto.conflicts,
})

const toReport = (dto: SyncReportDto): SyncReport => ({
	message: dto.message,
	conflicts: dto.conflicts,
})

const createTauriSync = (invoke: Invoke): SyncPort => ({
	status: async () => {
		const result = await call<SyncStatusDto>(invoke, 'sync_status')
		return result.success ? ok(toStatus(result.data)) : err(toSyncError(result.error))
	},
	init: async () => {
		const result = await call<SyncReportDto>(invoke, 'sync_init')
		return result.success ? ok(toReport(result.data)) : err(toSyncError(result.error))
	},
	pull: async () => {
		const result = await call<SyncReportDto>(invoke, 'sync_pull')
		return result.success ? ok(toReport(result.data)) : err(toSyncError(result.error))
	},
	commit: async message => {
		const result = await call<SyncReportDto>(invoke, 'sync_commit', { message })
		return result.success ? ok(toReport(result.data)) : err(toSyncError(result.error))
	},
	push: async () => {
		const result = await call<SyncReportDto>(invoke, 'sync_push')
		return result.success ? ok(toReport(result.data)) : err(toSyncError(result.error))
	},
	auto: async message => {
		const result = await call<SyncReportDto>(invoke, 'sync_auto', { message })
		return result.success ? ok(toReport(result.data)) : err(toSyncError(result.error))
	},
})

export { createTauriSync, toReport, toStatus }
export type { SyncReportDto, SyncStatusDto }
