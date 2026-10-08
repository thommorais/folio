import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createThemeAdapter } from './theme-adapter'

const stubSystem = (dark: boolean) => {
	const listeners = new Set<() => void>()
	let matches = dark

	window.matchMedia = vi.fn(
		() =>
			({
				get matches() {
					return matches
				},
				addEventListener: (_: string, listener: () => void) => listeners.add(listener),
				removeEventListener: (_: string, listener: () => void) => listeners.delete(listener),
			}) as unknown as MediaQueryList,
	)

	return {
		flip: () => {
			matches = !matches
			for (const listener of listeners) listener()
		},
	}
}

describe('theme adapter', () => {
	beforeEach(() => {
		localStorage.clear()
		document.documentElement.className = ''
	})

	afterEach(() => vi.restoreAllMocks())

	it('follows the system when nothing is stored', () => {
		stubSystem(true)

		const theme = createThemeAdapter()

		expect(theme.current()).toBe('system')
		expect(theme.resolved()).toBe('dark')
	})

	it('reads a stored theme', () => {
		stubSystem(true)
		localStorage.setItem('folio.theme', 'light')

		const theme = createThemeAdapter()

		expect(theme.current()).toBe('light')
		expect(theme.resolved()).toBe('light')
	})

	it('stores a chosen theme, applies it to the page and tells subscribers', () => {
		stubSystem(false)
		const theme = createThemeAdapter()
		const listener = vi.fn()
		theme.subscribe(listener)

		theme.set('dark')

		expect(localStorage.getItem('folio.theme')).toBe('dark')
		expect(document.documentElement.classList.contains('dark')).toBe(true)
		expect(theme.resolved()).toBe('dark')
		expect(listener).toHaveBeenCalledTimes(1)
	})

	it('follows a system change only while the theme is system', () => {
		const system = stubSystem(false)
		const theme = createThemeAdapter()
		const listener = vi.fn()
		theme.subscribe(listener)

		system.flip()
		expect(theme.resolved()).toBe('dark')
		expect(listener).toHaveBeenCalledTimes(1)

		theme.set('light')
		listener.mockClear()
		system.flip()

		expect(theme.resolved()).toBe('light')
		expect(listener).not.toHaveBeenCalled()
	})

	it('stops telling a subscriber once it unsubscribes', () => {
		stubSystem(false)
		const theme = createThemeAdapter()
		const listener = vi.fn()

		theme.subscribe(listener)()
		theme.set('dark')

		expect(listener).not.toHaveBeenCalled()
	})

	it('still themes the page when the store is blocked', () => {
		stubSystem(false)
		vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
			throw new Error('blocked')
		})
		const theme = createThemeAdapter()

		expect(() => theme.set('dark')).not.toThrow()
		expect(theme.resolved()).toBe('dark')
	})
})
