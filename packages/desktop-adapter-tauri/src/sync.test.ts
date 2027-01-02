import { describe, expect, it, vi } from 'vitest'
import type { Invoke } from './invoke'
import { createTauriSync } from './sync'

const invoke = (responses: Record<string, unknown>) =>
	vi.fn(async (command: string) => {
		const response = responses[command]
		if (response instanceof Error) throw response.message
		return response
	}) as unknown as Invoke

describe('createTauriSync', () => {
	it('runs a full sync with the message and maps the report', async () => {
		const call = invoke({ sync_auto: { message: 'committed; pulled; pushed', conflicts: [] } })

		const result = await createTauriSync(call).auto('folio: sync workspace')

		expect(call).toHaveBeenCalledWith('sync_auto', { message: 'folio: sync workspace' })
		expect(result).toEqual({ success: true, data: { message: 'committed; pulled; pushed', conflicts: [] } })
	})

	it('reports a failed git operation as unavailable', async () => {
		const result = await createTauriSync(invoke({ sync_auto: new Error('sync error: no upstream') })).auto('docs')

		expect(result).toEqual({ success: false, error: 'unavailable' })
	})
})
