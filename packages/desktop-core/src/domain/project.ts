import type { Ticket } from './ticket'

type Project = {
	readonly id: string
	readonly slug: string
	readonly name: string
	readonly description: string
	readonly client: string
	readonly domain: string
	readonly archived: boolean
}

type ProjectPulse = {
	readonly inFlight: number
	readonly lastActivity?: Date
}

const projectMark = (project: Pick<Project, 'name'>): string => project.name.trim().charAt(0).toUpperCase()

const projectPulse = (tickets: readonly Ticket[]): ProjectPulse => {
	const last = tickets.reduce<Date | undefined>(
		(latest, ticket) => (!latest || ticket.updatedAt > latest ? ticket.updatedAt : latest),
		undefined,
	)

	return {
		inFlight: tickets.filter(ticket => ticket.status === 'in_progress').length,
		...(last ? { lastActivity: last } : {}),
	}
}

export { projectMark, projectPulse }
export type { Project, ProjectPulse }
