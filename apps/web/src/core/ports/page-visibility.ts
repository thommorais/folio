type PageVisibilityPort = {
	readonly visible: () => boolean
	readonly onChange: (listener: () => void) => () => void
}

export type { PageVisibilityPort }
