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
	const find = (slug: string) => projects.find(project => project.slug === slug)
	const save = (next: Project): Project => {
		projects = projects.map(project => (project.id === next.id ? next : project))
		return next
	}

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
		rename: async (project, name) => {
			const found = find(project)
			if (!found) return err(ProjectsError.NotFound)
			const trimmed = name.trim()
			if (trimmed === '') return err(ProjectsError.Invalid)
			return ok(save({ ...found, name: trimmed }))
		},
		describe: async (project, description) => {
			const found = find(project)
			if (!found) return err(ProjectsError.NotFound)
			return ok(save({ ...found, description }))
		},
		setArchived: async (project, archived) => {
			const found = find(project)
			if (!found) return err(ProjectsError.NotFound)
			return ok(save({ ...found, archived }))
		},
	}
}

export { createFixtureProjects, DEMO_PROJECTS }
