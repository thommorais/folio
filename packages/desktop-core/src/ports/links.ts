type LinksPort = {
	readonly onOpen: (handler: (url: string) => void) => () => void
}

export type { LinksPort }
