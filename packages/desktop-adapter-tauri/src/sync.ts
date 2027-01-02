import type { SyncReport } from '@thom/desktop-core/domain/sync'
import { SyncError, type SyncPort } from '@thom/desktop-core/ports/sync'
import { err, ok } from '@thom/safe-return'
import { type CallFailure, call, type Invoke } from './invoke'

type SyncReportDto = {
	readonly message: string
	readonly conflicts: readonly string[]
}

const toSyncError = (_failure: CallFailure): SyncError => SyncError.Unavailable

const toReport = (dto: SyncReportDto): SyncReport => ({
	message: dto.message,
	conflicts: dto.conflicts,
})

const createTauriSync = (invoke: Invoke): SyncPort => ({
	auto: async message => {
		const result = await call<SyncReportDto>(invoke, 'sync_auto', { message })
		return result.success ? ok(toReport(result.data)) : err(toSyncError(result.error))
	},
})

export { createTauriSync, toReport }
export type { SyncReportDto }
