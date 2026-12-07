import type { Safe } from '@thom/safe-return'
import type { Account, WorkspaceInfo } from '../domain/workspace'

const WorkspaceError = {
	NotOpen: 'not-open',
	NotFound: 'not-found',
	NoWorkspace: 'no-workspace',
	Unavailable: 'unavailable',
} as const

type WorkspaceError = (typeof WorkspaceError)[keyof typeof WorkspaceError]

type WorkspacePort = {
	readonly status: () => Promise<Safe<WorkspaceInfo, WorkspaceError>>
	readonly open: (path: string) => Promise<Safe<WorkspaceInfo, WorkspaceError>>
	readonly create: (path: string, name: string) => Promise<Safe<WorkspaceInfo, WorkspaceError>>
}

type AccountPort = {
	readonly current: () => Account
}

export { WorkspaceError }
export type { AccountPort, WorkspacePort }
