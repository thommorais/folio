import { createEffect, createSignal } from 'solid-js'

const [revision, setRevision] = createSignal(0)
const dataRevision = revision
const refreshData = () => setRevision(value => value + 1)

const useDataRefresh = (reload: () => void) => {
	let first = true
	createEffect(
		() => revision(),
		() => {
			if (first) {
				first = false
				return
			}
			reload()
		},
	)
}

const installRefreshListener = (extra?: () => void): (() => void) => {
	let last = 0
	const refresh = () => {
		if (document.visibilityState === 'hidden') return
		const now = Date.now()
		if (now - last < 2000) return
		last = now
		refreshData()
		extra?.()
	}
	const onFocus = () => refresh()
	const onVisibility = () => {
		if (document.visibilityState === 'visible') refresh()
	}
	window.addEventListener('focus', onFocus)
	document.addEventListener('visibilitychange', onVisibility)
	return () => {
		window.removeEventListener('focus', onFocus)
		document.removeEventListener('visibilitychange', onVisibility)
	}
}

export { dataRevision, installRefreshListener, refreshData, useDataRefresh }
