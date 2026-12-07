import { describe, expect, it } from 'vitest'
import { applyTheme, nextTheme, storedTheme } from './theme'

const storage = (value: string | null) => ({ getItem: () => value })

describe('storedTheme', () => {
	it('reads a saved theme and falls back to the system theme', () => {
		expect(storedTheme(storage('dark'))).toBe('dark')
		expect(storedTheme(storage('purple'))).toBe('system')
		expect(storedTheme(storage(null))).toBe('system')
	})
})

describe('nextTheme', () => {
	it('cycles system, light, dark', () => {
		expect([nextTheme('system'), nextTheme('light'), nextTheme('dark')]).toEqual(['light', 'dark', 'system'])
	})
})

describe('applyTheme', () => {
	it('sets one theme class on the root and none for the system theme', () => {
		const root = document.createElement('html')

		applyTheme('dark', root)
		expect(root.className).toBe('dark')
		applyTheme('system', root)
		expect(root.className).toBe('')
	})
})
