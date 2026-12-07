import { describe, expect, it } from 'vitest'
import { projectMark, projectPulse } from './project'
import type { Ticket } from './ticket'

const ticket = (status: Ticket['status'], updatedAt: string): Ticket => ({
	id: updatedAt,
	slug: updatedAt,
	projectId: 'folio',
	title: '',
	body: '',
	status,
	priority: 'medium',
	dependsOn: [],
	relatedTo: [],
	tags: [],
	note: '',
	resolution: '',
	assignee: '',
	archived: false,
	createdAt: new Date(updatedAt),
	updatedAt: new Date(updatedAt),
})

describe('projectMark', () => {
	it('uses the first letter of the name in upper case', () => {
		expect(projectMark({ name: ' folio' })).toBe('F')
	})
})

describe('projectPulse', () => {
	it('counts tickets in progress and finds the latest update', () => {
		expect(
			projectPulse([
				ticket('in_progress', '2026-12-01T10:00:00Z'),
				ticket('open', '2026-12-04T10:00:00Z'),
				ticket('in_progress', '2026-12-02T10:00:00Z'),
			]),
		).toEqual({ inFlight: 2, lastActivity: new Date('2026-12-04T10:00:00Z') })
	})

	it('has no last activity without tickets', () => {
		expect(projectPulse([])).toEqual({ inFlight: 0 })
	})
})
