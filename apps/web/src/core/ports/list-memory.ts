type ListSearch = Record<string, unknown>

type ListMemoryPort = {
	readonly remember: (list: string, search: ListSearch) => void
	readonly restore: (list: string, search: ListSearch) => ListSearch | undefined
}

export type { ListMemoryPort, ListSearch }
