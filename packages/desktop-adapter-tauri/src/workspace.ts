import { WorkspaceError, type WorkspacePort } from '@thom/desktop-core/ports/workspace'
import { err } from '@thom/safe-return'
import type { WorkspaceDto } from './dto'
import { type CallFailure, call, type Invoke } from './invoke'

const toWorkspaceError = (failure: CallFailure): WorkspaceError =>
	failure === 'not-open'
		? WorkspaceError.NotOpen
		: failure === 'not-found'
			? WorkspaceError.NotFound
			: failure === 'no-workspace'
				? WorkspaceError.NoWorkspace
				: WorkspaceError.Unavailable

const createTauriWorkspace = (invoke: Invoke): WorkspacePort => ({
	status: async () => {
		const result = await call<WorkspaceDto>(invoke, 'workspace_status')
		return result.success ? result : err(toWorkspaceError(result.error))
	},
	open: async path => {
		const result = await call<WorkspaceDto>(invoke, 'open_workspace', { path })
		return result.success ? result : err(toWorkspaceError(result.error))
	},
	create: async (path, name) => {
		const result = await call<WorkspaceDto>(invoke, 'create_workspace', { path, name })
		return result.success ? result : err(toWorkspaceError(result.error))
	},
})

export { createTauriWorkspace }
