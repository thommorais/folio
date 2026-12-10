type WorkspaceInfo = {
	readonly name: string
	readonly root: string
	readonly projects: number
	readonly tickets: number
	readonly user?: string
}

type Account = {
	readonly name: string
}

const initials = (name: string): string =>
	name
		.trim()
		.split(/\s+/)
		.filter(Boolean)
		.slice(0, 2)
		.map(word => word.charAt(0).toUpperCase())
		.join('')

export { initials }
export type { Account, WorkspaceInfo }
