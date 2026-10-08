type ProjectScope = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

type LastProjectPort = {
	readonly remember: (scope: ProjectScope) => void
	readonly resume: () => ProjectScope | undefined
	readonly settle: () => void
}

export type { LastProjectPort, ProjectScope }
