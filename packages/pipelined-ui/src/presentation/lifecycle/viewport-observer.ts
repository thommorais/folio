export type ViewportObserver = {
	attach: () => void
	detach: () => void
}

type ViewportObserverConfig = {
	onChange: () => void
	host: Element
}

export const createViewportObserver = ({ onChange, host }: ViewportObserverConfig): ViewportObserver => {
	let frame = 0
	let resizeObserver: ResizeObserver | undefined
	let mutationObserver: MutationObserver | undefined

	const schedule = (): void => {
		if (frame) return

		frame = requestAnimationFrame(() => {
			frame = 0
			onChange()
		})
	}

	const isSelfMutation = (records: ReadonlyArray<MutationRecord>): boolean =>
		records.every(record => record.target === host || host.contains(record.target))

	const onMutate = (records: MutationRecord[]): void => {
		if (isSelfMutation(records)) return
		schedule()
	}

	return {
		attach: (): void => {
			window.addEventListener('scroll', schedule, { passive: true })
			window.addEventListener('resize', schedule, { passive: true })

			resizeObserver = new ResizeObserver(schedule)
			resizeObserver.observe(document.documentElement)
			resizeObserver.observe(document.body)

			mutationObserver = new MutationObserver(onMutate)
			mutationObserver.observe(document.body, {
				childList: true,
				subtree: true,
				attributes: true,
				attributeFilter: ['class', 'style', 'hidden'],
			})
		},

		detach: (): void => {
			if (frame) cancelAnimationFrame(frame)
			frame = 0

			window.removeEventListener('scroll', schedule)
			window.removeEventListener('resize', schedule)

			resizeObserver?.disconnect()
			resizeObserver = undefined

			mutationObserver?.disconnect()
			mutationObserver = undefined
		},
	}
}
