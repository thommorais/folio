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
