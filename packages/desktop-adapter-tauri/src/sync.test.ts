import { describe, expect, it, vi } from 'vitest'
import type { Invoke } from './invoke'
import { createTauriSync } from './sync'

const invoke = (responses: Record<string, unknown>) =>
	vi.fn(async (command: string) => {
		const response = responses[command]
		if (response instanceof Error) throw response.message
		return response
	}) as unknown as Invoke

const status = {
	is_repo: true,
	branch: 'main',
	dirty: true,
	ahead: 2,
	behind: 1,
	conflicts: [],
}

describe('createTauriSync', () => {
	it('maps the git status into the domain shape', async () => {
		const sync = createTauriSync(invoke({ sync_status: status }))

		const result = await sync.status()

		expect(result).toEqual({
			success: true,
			data: { isRepo: true, branch: 'main', dirty: true, ahead: 2, behind: 1, conflicts: [] },
		})
	})

	it('treats a missing branch as absent', async () => {
		const result = await createTauriSync(invoke({ sync_status: { ...status, branch: null } })).status()

		expect(result.success && result.data.branch).toBeUndefined()
	})

	it('sends a commit message and maps the report', async () => {
		const sync = createTauriSync(invoke({ sync_commit: { message: 'committed: docs', conflicts: [] } }))

		const result = await sync.commit('docs')

		expect(sync).toBeDefined()
		expect(result).toEqual({ success: true, data: { message: 'committed: docs', conflicts: [] } })
	})

	it('runs a full sync with the message and maps the report', async () => {
		const call = invoke({ sync_auto: { message: 'committed; pulled; pushed', conflicts: [] } })

		const result = await createTauriSync(call).auto('folio: sync workspace')

		expect(call).toHaveBeenCalledWith('sync_auto', { message: 'folio: sync workspace' })
		expect(result).toEqual({ success: true, data: { message: 'committed; pulled; pushed', conflicts: [] } })
	})

	it('reports a failed git operation as unavailable', async () => {
		const result = await createTauriSync(invoke({ sync_pull: new Error('sync error: no upstream') })).pull()

		expect(result).toEqual({ success: false, error: 'unavailable' })
	})
})
