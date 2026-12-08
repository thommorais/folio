import { ProjectsError } from '@thom/desktop-core/ports/projects'
import { describe, expect, it } from 'vitest'
import { createFixtureProjects } from './projects'

describe('createFixtureProjects', () => {
	it('adds a created project to the list with a free slug', async () => {
		const projects = createFixtureProjects()

		const created = await projects.create('  Folio  ')
		const listed = await projects.list()

		expect(created.success && [created.data.name, created.data.slug]).toEqual(['Folio', 'folio-2'])
		expect(listed.success && listed.data.map(project => project.slug)).toContain('folio-2')
	})

	it('refuses a name without letters or digits', async () => {
		expect(await createFixtureProjects().create(' -- ')).toEqual({ success: false, error: ProjectsError.Invalid })
	})
})

describe('createFixtureProjects writes', () => {
	it('renames, describes and archives a project', async () => {
		const projects = createFixtureProjects()

		const renamed = await projects.rename('folio', '  Folio App  ')
		expect(renamed.success && renamed.data.name).toBe('Folio App')

		const described = await projects.describe('folio', 'The shared channel.')
		expect(described.success && described.data.description).toBe('The shared channel.')

		const archived = await projects.setArchived('folio', true)
		expect(archived.success && archived.data.archived).toBe(true)

		const listed = await projects.list()
		expect(listed.success && listed.data.find(project => project.slug === 'folio')?.name).toBe('Folio App')
	})

	it('refuses a blank rename and a missing project', async () => {
		const projects = createFixtureProjects()

		expect(await projects.rename('folio', '   ')).toEqual({ success: false, error: 'invalid' })
		expect(await projects.rename('missing', 'Name')).toEqual({ success: false, error: 'not-found' })
	})
})
