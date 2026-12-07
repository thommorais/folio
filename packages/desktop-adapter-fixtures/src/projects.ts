import type { Project } from '@thom/desktop-core/domain/project'
import type { ProjectsPort } from '@thom/desktop-core/ports/projects'
import { ok } from '@thom/safe-return'

const project = (slug: string, name: string, description: string): Project => ({
	id: slug,
	slug,
	name,
	description,
	client: '',
	domain: '',
	archived: false,
})

const DEMO_PROJECTS: readonly Project[] = [
	project('folio', 'folio', 'Shared workspace an agent writes to: plans, tickets, work logs and docs.'),
	project(
		'welligence-web',
		'Welligence Web',
		'Upstream asset valuation platform. Rails shell plus a TanStack Router SPA.',
	),
	project(
		'scenarios',
		'Scenarios',
		'One record for every situation the interface has to explain. Read each Situation line.',
	),
]

const createFixtureProjects = (): ProjectsPort => ({
	list: async () => ok(DEMO_PROJECTS),
})

export { createFixtureProjects, DEMO_PROJECTS }
