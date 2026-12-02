import { describe, expect, it, vi } from 'vitest'
import { createBadgeAdapter } from './badge-adapter'

const dockOf = () => ({
	set: vi.fn(async (_label: string) => {}),
	remove: vi.fn(async () => {}),
})

describe('createBadgeAdapter', () => {
	it('shows the count on the Dock icon', async () => {
		const dock = dockOf()

		expect(await createBadgeAdapter(dock).show(3)).toEqual({ success: true, value: undefined })
		expect(dock.set).toHaveBeenCalledWith('3')
		expect(dock.remove).not.toHaveBeenCalled()
	})

	it('removes the badge at zero', async () => {
		const dock = dockOf()

		await createBadgeAdapter(dock).show(0)

		expect(dock.remove).toHaveBeenCalled()
		expect(dock.set).not.toHaveBeenCalled()
	})

	it('fails with the Dock error', async () => {
		const dock = { set: async () => Promise.reject(new Error('no dock')), remove: async () => {} }

		expect(await createBadgeAdapter(dock).show(1)).toMatchObject({ success: false, error: { message: 'no dock' } })
	})
})
