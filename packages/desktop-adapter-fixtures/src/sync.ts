import type { SyncStatus } from '@thom/desktop-core/domain/sync'
import { type SyncPort } from '@thom/desktop-core/ports/sync'
import { ok } from '@thom/safe-return'

const DEMO_SYNC: SyncStatus = {
	isRepo: true,
	branch: 'feat/desktop-finish-integration',
	dirty: false,
	ahead: 0,
	behind: 0,
	conflicts: [],
}

const createFixtureSync = (seed: SyncStatus = DEMO_SYNC): SyncPort => {
	let status = seed

	return {
		status: async () => ok(status),
		init: async () => {
			status = { ...status, isRepo: true }
			return ok({ message: 'initialized git repository', conflicts: [] })
		},
		pull: async () => ok({ message: 'pulled', conflicts: [] }),
		commit: async message => {
			status = { ...status, dirty: false }
			return ok({ message: `committed: ${message}`, conflicts: [] })
		},
		push: async () => {
			status = { ...status, ahead: 0, behind: 0 }
			return ok({ message: 'pushed', conflicts: [] })
		},
		auto: async message => {
			status = { ...status, dirty: false, ahead: 0, behind: 0 }
			return ok({ message: `committed: ${message}; pulled; pushed`, conflicts: [] })
		},
	}
}

export { createFixtureSync, DEMO_SYNC }
