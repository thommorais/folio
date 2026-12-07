import type { Project } from '@thom/desktop-core/domain/project'
import { ProjectsError, type ProjectsPort } from '@thom/desktop-core/ports/projects'
import { err, ok } from '@thom/safe-return'
import { freeSlug, slugOf } from './slug'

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

const createFixtureProjects = (): ProjectsPort => {
	let projects = DEMO_PROJECTS

	return {
		list: async () => ok(projects),
		create: async input => {
			const name = input.trim()
			const base = slugOf(name)
			if (base === '') return err(ProjectsError.Invalid)
			const created = project(freeSlug(base, new Set(projects.map(item => item.slug))), name, '')
			projects = [...projects, created]
			return ok(created)
		},
	}
}

export { createFixtureProjects, DEMO_PROJECTS }
