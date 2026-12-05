export type Workspace = {
	name: string
	root: string
	projects: number
	tickets: number
}

export type Project = {
	slug: string
	name: string
	description: string
	client: string
	domain: string
	archived: boolean
}

export type Ticket = {
	slug: string
	project_id: string
	title: string
	body: string
	status: string
	priority: string
	size: number | null
	note: string
	resolution: string
	parent_id: string | null
	plan_id: string | null
	tags: string[]
	archived: boolean
	updated_at: string
}
