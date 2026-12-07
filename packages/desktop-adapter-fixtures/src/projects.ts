import type { Project } from '@thom/desktop-core/domain/project'
import { ProjectsError, type ProjectsPort } from '@thom/desktop-core/ports/projects'
import { err, ok } from '@thom/safe-return'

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

const slugOf = (name: string): string =>
	name
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')

const createFixtureProjects = (): ProjectsPort => {
	let projects = DEMO_PROJECTS

	return {
		list: async () => ok(projects),
		create: async input => {
			const name = input.trim()
			const base = slugOf(name)
			if (base === '') return err(ProjectsError.Invalid)
			const taken = new Set(projects.map(item => item.slug))
			let slug = base
			for (let suffix = 2; taken.has(slug); suffix += 1) slug = `${base}-${suffix}`
			const created = project(slug, name, '')
			projects = [...projects, created]
			return ok(created)
		},
	}
}

export { createFixtureProjects, DEMO_PROJECTS }
