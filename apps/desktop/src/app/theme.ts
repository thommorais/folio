import { createSignal } from 'solid-js'

const THEMES = ['system', 'light', 'dark'] as const

type Theme = (typeof THEMES)[number]

const STORAGE_KEY = 'folio.theme'

const isTheme = (value: unknown): value is Theme => THEMES.includes(value as Theme)

const storedTheme = (storage: Pick<Storage, 'getItem'> = window.localStorage): Theme => {
	const value = storage.getItem(STORAGE_KEY)
	return isTheme(value) ? value : 'system'
}

const nextTheme = (theme: Theme): Theme => THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length] ?? 'system'

const applyTheme = (theme: Theme, root: HTMLElement = document.documentElement) => {
	root.classList.toggle('light', theme === 'light')
	root.classList.toggle('dark', theme === 'dark')
}

const createThemeControl = (storage: Pick<Storage, 'getItem' | 'setItem'> = window.localStorage) => {
	const [theme, setTheme] = createSignal<Theme>(storedTheme(storage))

	const cycle = () => {
		const next = nextTheme(theme())
		storage.setItem(STORAGE_KEY, next)
		applyTheme(next)
		setTheme(next)
	}

	return { theme, cycle }
}

export { applyTheme, createThemeControl, nextTheme, storedTheme, THEMES }
export type { Theme }
