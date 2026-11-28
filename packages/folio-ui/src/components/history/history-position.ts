type HistoryAction = 'PUSH' | 'REPLACE' | 'FORWARD' | 'BACK' | 'GO'

type HistoryPosition = {
	readonly index: number
	readonly top: number
}

const startPosition = (index: number): HistoryPosition => ({ index, top: index })

const nextPosition = (position: HistoryPosition, action: HistoryAction, index: number): HistoryPosition => {
	if (action === 'PUSH') return { index, top: index }

	return { index, top: Math.max(position.top, index) }
}

const canGoBack = (position: HistoryPosition): boolean => position.index > 0

const canGoForward = (position: HistoryPosition): boolean => position.index < position.top

export { canGoBack, canGoForward, nextPosition, startPosition }
export type { HistoryAction, HistoryPosition }
