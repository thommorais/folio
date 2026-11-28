import { tinykeys } from 'tinykeys'

export type ThreadListKeydownHandler = {
	detach: () => void
}

type ThreadListKeydownHandlerConfig = {
	host: HTMLElement
	shadow: ShadowRoot
}

const focusRowAt = (shadow: ShadowRoot, from: Element, delta: number): void => {
	const rows = Array.from(shadow.querySelectorAll<HTMLButtonElement>('.thread-row'))
	const currentIndex = rows.indexOf(from.closest('.thread-row') as HTMLButtonElement)
	if (currentIndex === -1) return

	const nextIndex = (currentIndex + delta + rows.length) % rows.length
	rows[nextIndex]?.focus()
}

export const createThreadListKeydownHandler = ({
	host,
	shadow,
}: ThreadListKeydownHandlerConfig): ThreadListKeydownHandler => {
	const unsubscribe = tinykeys(host, {
		ArrowDown: event => {
			const target = event.composedPath()[0]
			if (!(target instanceof Element) || !target.closest('.thread-row')) return
			event.preventDefault()
			focusRowAt(shadow, target, 1)
		},
		ArrowUp: event => {
			const target = event.composedPath()[0]
			if (!(target instanceof Element) || !target.closest('.thread-row')) return
			event.preventDefault()
			focusRowAt(shadow, target, -1)
		},
	})

	return {
		detach: unsubscribe,
	}
}
