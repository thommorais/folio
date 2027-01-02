import type { SyncPort } from '@thom/desktop-core/ports/sync'
import { ok } from '@thom/safe-return'

const createFixtureSync = (): SyncPort => ({
	auto: async message => ok({ message: `committed: ${message}; pulled; pushed`, conflicts: [] }),
})

export { createFixtureSync }
