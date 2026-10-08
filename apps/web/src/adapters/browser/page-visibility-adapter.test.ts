import { afterEach, describe, expect, it, vi } from 'vitest'
import { createPageVisibilityAdapter } from './page-visibility-adapter'

const setVisibility = (state: DocumentVisibilityState) => {
	Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => state })
	document.dispatchEvent(new Event('visibilitychange'))
}

describe('page visibility adapter', () => {
	afterEach(() => setVisibility('visible'))

	it('reports whether the page is visible', () => {
		const visibility = createPageVisibilityAdapter()

		setVisibility('hidden')
		expect(visibility.visible()).toBe(false)

		setVisibility('visible')
		expect(visibility.visible()).toBe(true)
	})

	it('tells a listener when visibility changes', () => {
		const listener = vi.fn()
		const stop = createPageVisibilityAdapter().onChange(listener)

		setVisibility('hidden')

		expect(listener).toHaveBeenCalledTimes(1)
		stop()
	})

	it('stops telling a listener once it is removed', () => {
		const listener = vi.fn()
		createPageVisibilityAdapter().onChange(listener)()

		setVisibility('hidden')

		expect(listener).not.toHaveBeenCalled()
	})
})
