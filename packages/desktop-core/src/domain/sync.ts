type SyncStatus = {
	readonly isRepo: boolean
	readonly branch?: string
	readonly dirty: boolean
	readonly ahead: number
	readonly behind: number
	readonly conflicts: readonly string[]
}

type SyncReport = {
	readonly message: string
	readonly conflicts: readonly string[]
}

export type { SyncReport, SyncStatus }
