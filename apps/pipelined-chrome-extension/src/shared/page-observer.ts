// Hash changes and browser history emit events. pushState/replaceState do not,
// so check for those without patching the host application's history methods.
export const createPageObserver = (current: () => string, onChange: () => void, target: EventTarget = window) => {
	let page = current()
	let timer: ReturnType<typeof setInterval> | undefined
	const check = () => {
		const next = current()
		if (next === page) return
		page = next
		onChange()
	}
	return {
		attach: () => {
			if (timer !== undefined) return
			page = current()
			target.addEventListener('hashchange', check)
			target.addEventListener('popstate', check)
			timer = setInterval(check, 500)
		},
		detach: () => {
			clearInterval(timer)
			timer = undefined
			target.removeEventListener('hashchange', check)
			target.removeEventListener('popstate', check)
		},
	}
}
