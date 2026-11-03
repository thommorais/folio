import { browser } from 'wxt/browser'
import { ENABLED_STORAGE_KEY } from './storage-keys'

type EnabledMap = Record<string, boolean>

const readMap = async (): Promise<EnabledMap> => {
	const stored = await browser.storage.local.get(ENABLED_STORAGE_KEY)
	return (stored[ENABLED_STORAGE_KEY] as EnabledMap | undefined) ?? {}
}

export const isEnabled = async (origin: string): Promise<boolean> => {
	const map = await readMap()
	// Opt-out, not opt-in: the widget shows unless this origin was explicitly turned off.
	return map[origin] ?? true
}

export const setEnabled = async (origin: string, enabled: boolean): Promise<void> => {
	const map = await readMap()
	await browser.storage.local.set({ [ENABLED_STORAGE_KEY]: { ...map, [origin]: enabled } })
}
