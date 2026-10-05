import { ActionEvent } from '_/types'

type Entity = Record<'id', unknown>

const foldUpdates = <T extends Entity>(items: ReadonlyArray<T>, item: T, action: ActionEvent) => {
	if (action === 'delete') {
		return items.filter(existing => existing.id !== item.id)
	}

	const index = items.findIndex(existing => existing.id === item.id)

	if (index === -1) {
		return [...items, item]
	}

	return items.map((existing, at) => (at === index ? item : existing))
}

export { foldUpdates }
