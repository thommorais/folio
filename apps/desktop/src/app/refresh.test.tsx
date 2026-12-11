import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import { ok } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { mountApp, settle, useAppTests } from '_/test/render-app'

useAppTests()

describe('external refresh', () => {
	it('reloads project data when the window regains focus', async () => {
		const list = vi.fn<TicketsPort['list']>(async () => ok([]))
		const tickets: TicketsPort = {
			list,
			get: async () => ok({} as never),
			create: async () => ok({} as never),
			edit: async () => ok({} as never),
			setStatus: async () => ok({} as never),
			resolve: async () => ok({} as never),
		}
		await mountApp('/projects/folio/activity', { tickets })
		const initial = list.mock.calls.length

		window.dispatchEvent(new Event('focus'))
		await settle()

		expect(list.mock.calls.length).toBeGreaterThan(initial)
	})
})
