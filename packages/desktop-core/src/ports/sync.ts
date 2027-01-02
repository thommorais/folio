import type { Safe } from '@thom/safe-return'
import type { SyncReport } from '../domain/sync'

const SyncError = {
	Unavailable: 'unavailable',
} as const

type SyncError = (typeof SyncError)[keyof typeof SyncError]

type SyncPort = {
	readonly auto: (message: string) => Promise<Safe<SyncReport, SyncError>>
}

export { SyncError }
export type { SyncPort }
