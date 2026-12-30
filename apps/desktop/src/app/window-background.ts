import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

const rgbOf = (color: string): [number, number, number] | undefined => {
	const [red, green, blue] = (color.match(/\d+/g) ?? []).map(Number)
	return red === undefined || green === undefined || blue === undefined ? undefined : [red, green, blue]
}

const paintWindow = () => {
	const color = rgbOf(getComputedStyle(document.documentElement).backgroundColor)
	if (color) void getCurrentWindow().setBackgroundColor(color)
}

const followThemeBackground = () => {
	if (!isTauri()) return
	paintWindow()
	new MutationObserver(paintWindow).observe(document.documentElement, { attributeFilter: ['class'] })
	window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', paintWindow)
}

export { followThemeBackground, rgbOf }
