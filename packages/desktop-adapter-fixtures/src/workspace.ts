import { ok } from '@thom/safe-return'
import type { AccountPort, WorkspacePort } from '@thom/desktop-core/ports/workspace'
import { DEMO_PROJECTS } from './projects'
import { DEMO_TICKETS } from './tickets'

const DEMO_WORKSPACE = {
	name: 'Demo workspace',
	root: '~/demo',
	projects: DEMO_PROJECTS.length,
	tickets: DEMO_TICKETS.length,
	user: 'Demo User',
}

const createFixtureWorkspace = (): WorkspacePort => ({
	status: async () => ok(DEMO_WORKSPACE),
	open: async () => ok(DEMO_WORKSPACE),
	create: async () => ok(DEMO_WORKSPACE),
})

const createFixtureAccount = (): AccountPort => ({
	current: () => ({ name: 'Demo User' }),
})

export { createFixtureAccount, createFixtureWorkspace, DEMO_WORKSPACE }
