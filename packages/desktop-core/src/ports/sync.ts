import type { Safe } from '@thom/safe-return'
import type { SyncReport, SyncStatus } from '../domain/sync'

const SyncError = {
	Unavailable: 'unavailable',
} as const

type SyncError = (typeof SyncError)[keyof typeof SyncError]

type SyncPort = {
	readonly status: () => Promise<Safe<SyncStatus, SyncError>>
	readonly init: () => Promise<Safe<SyncReport, SyncError>>
	readonly pull: () => Promise<Safe<SyncReport, SyncError>>
	readonly commit: (message: string) => Promise<Safe<SyncReport, SyncError>>
	readonly push: () => Promise<Safe<SyncReport, SyncError>>
	readonly auto: (message: string) => Promise<Safe<SyncReport, SyncError>>
}

export { SyncError }
export type { SyncPort }
