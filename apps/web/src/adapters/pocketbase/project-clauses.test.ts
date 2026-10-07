import { describe, expect, it } from 'vitest'
import { projectClauses } from './project-clauses'

describe('projectClauses', () => {
	it('scopes by slug, domain and client', () => {
		expect(projectClauses('acme/web/api').map(clause => [clause.field, clause.value])).toEqual([
			['project.slug', 'api'],
			['project.domain.slug', 'web'],
			['project.domain.client.slug', 'acme'],
		])
	})

	it('matches nothing for a ref that is only a slug, rather than any project with that slug', () => {
		const values = projectClauses('api').map(clause => clause.value)

		expect(values).toEqual(['-', '-', 'api'])
	})
})
