import { afterEach, describe, expect, it, vi } from 'vitest'
import { followThemeBackground, rgbOf } from './window-background'

const tauri = vi.hoisted(() => ({ isTauri: vi.fn(() => true), setBackgroundColor: vi.fn(async () => {}) }))

vi.mock('@tauri-apps/api/core', () => ({ isTauri: tauri.isTauri }))
vi.mock('@tauri-apps/api/window', () => ({
	getCurrentWindow: () => ({ setBackgroundColor: tauri.setBackgroundColor }),
}))

const scheme = () => {
	const listeners: (() => void)[] = []
	vi.stubGlobal('matchMedia', () => ({ addEventListener: (_: string, listener: () => void) => listeners.push(listener) }))
	return () => {
		for (const listener of listeners) listener()
	}
}

afterEach(() => {
	vi.unstubAllGlobals()
	vi.clearAllMocks()
	document.documentElement.removeAttribute('style')
	document.documentElement.className = ''
})

describe('rgbOf', () => {
	it('reads the channels of a computed colour', () => {
		expect(rgbOf('rgb(38, 38, 38)')).toEqual([38, 38, 38])
		expect(rgbOf('transparent')).toBeUndefined()
	})
})

describe('followThemeBackground', () => {
	it('paints the window again when the theme or the system appearance changes', async () => {
		const changeScheme = scheme()
		document.documentElement.style.backgroundColor = 'rgb(255, 255, 255)'

		followThemeBackground()
		expect(tauri.setBackgroundColor).toHaveBeenLastCalledWith([255, 255, 255])

		document.documentElement.style.backgroundColor = 'rgb(38, 38, 38)'
		document.documentElement.classList.add('dark')
		await vi.waitFor(() => expect(tauri.setBackgroundColor).toHaveBeenLastCalledWith([38, 38, 38]))

		document.documentElement.style.backgroundColor = 'rgb(1, 2, 3)'
		changeScheme()
		expect(tauri.setBackgroundColor).toHaveBeenLastCalledWith([1, 2, 3])
	})

	it('does nothing outside the desktop app', () => {
		tauri.isTauri.mockReturnValueOnce(false)

		followThemeBackground()

		expect(tauri.setBackgroundColor).not.toHaveBeenCalled()
	})
})
