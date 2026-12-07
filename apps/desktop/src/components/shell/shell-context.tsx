import type { Project } from '@thom/desktop-core/domain/project'
import type { WorkspaceInfo } from '@thom/desktop-core/domain/workspace'
import { createContext, useContext } from 'solid-js'

type Shell = {
	readonly workspace: () => WorkspaceInfo
	readonly projects: () => readonly Project[]
	readonly reload: () => void
}

const ShellContext = createContext<Shell>()

const useShell = (): Shell => useContext(ShellContext)

export { ShellContext, useShell }
export type { Shell }
