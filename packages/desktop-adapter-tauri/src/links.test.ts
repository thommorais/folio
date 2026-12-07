import { describe, expect, it, vi } from 'vitest'
import { createTauriLinks, type DeepLinkApi } from './links'

const settle = async () => {
	for (let round = 0; round < 5; round++) await Promise.resolve()
}

const fakeDeepLink = (current: string[] | null = null) => {
	let listener: ((urls: string[]) => void) | undefined
	const unlisten = vi.fn()
	const api: DeepLinkApi = {
		getCurrent: async () => current,
		onOpenUrl: async handler => {
			listener = handler
			return unlisten
		},
	}
	return { api, unlisten, emit: (urls: string[]) => listener?.(urls) }
}

describe('createTauriLinks', () => {
	it('passes on the links that started the app', async () => {
		const { api } = fakeDeepLink(['folio://inbox'])
		const handler = vi.fn()

		createTauriLinks(api).onOpen(handler)
		await settle()

		expect(handler.mock.calls).toEqual([['folio://inbox']])
	})

	it('passes on each link opened while the app runs', async () => {
		const deepLink = fakeDeepLink()
		const handler = vi.fn()

		createTauriLinks(deepLink.api).onOpen(handler)
		await settle()
		deepLink.emit(['folio://inbox', 'folio://checks'])

		expect(handler.mock.calls).toEqual([['folio://inbox'], ['folio://checks']])
	})

	it('stops listening when stopped', async () => {
		const deepLink = fakeDeepLink()

		const stop = createTauriLinks(deepLink.api).onOpen(vi.fn())
		await settle()
		stop()

		expect(deepLink.unlisten).toHaveBeenCalledOnce()
	})

	it('stops listening when stopped before the listener is ready', async () => {
		const deepLink = fakeDeepLink()

		const stop = createTauriLinks(deepLink.api).onOpen(vi.fn())
		stop()
		await settle()

		expect(deepLink.unlisten).toHaveBeenCalledOnce()
	})
})
