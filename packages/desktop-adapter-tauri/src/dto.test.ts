import { describe, expect, it } from 'vitest'
import { toEntry, toSearchHit, toTicket } from './dto'
import type { EntryDto, SearchHitDto, TicketDto } from './dto'

const ticket: TicketDto = {
	id: 't1',
	slug: 'callback',
	project_id: 'p1',
	title: 'Callback',
	body: '',
	status: 'done',
	priority: 'medium',
	size: null,
	note: '',
	resolution: '',
	parent_id: null,
	plan_id: null,
	depends_on: [],
	related_to: [],
	tags: [],
	assignee: '',
	due_date: null,
	wayfinder: null,
	archived: true,
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	started_at: '2026-12-01T11:00:00Z',
	closed_at: '2026-12-02T09:00:00Z',
	updated_by: 'ann@example.com',
	archived_at: '2026-12-02T10:00:00Z',
	archived_by: 'bob@example.com',
}

const entry: EntryDto = {
	id: 'e1',
	project_id: 'p1',
	ticket_id: null,
	plan_id: null,
	kind: 'doc',
	slug: 'quirks',
	title: 'Quirks',
	body: '',
	branch: '',
	pr: '',
	external_ref: '',
	outcome: null,
	created_by: '',
	tags: [],
	created_at: '2026-12-01T10:00:00Z',
	updated_at: '2026-12-02T10:00:00Z',
	updated_by: 'ann@example.com',
	archived: true,
	archived_at: '2026-12-02T10:00:00Z',
	archived_by: 'ann@example.com',
}

const hit: SearchHitDto = {
	kind: 'ticket',
	id: 't1',
	project_slug: 'folio',
	slug: 'callback',
	title: 'Callback',
	snippet: '',
	archived: true,
}

describe('audit fields', () => {
	it('maps the ticket lifecycle and audit fields', () => {
		expect(toTicket(ticket)).toMatchObject({
			startedAt: new Date('2026-12-01T11:00:00Z'),
			closedAt: new Date('2026-12-02T09:00:00Z'),
			updatedBy: 'ann@example.com',
			archivedAt: new Date('2026-12-02T10:00:00Z'),
			archivedBy: 'bob@example.com',
		})
	})

	it('leaves out audit fields that are empty', () => {
		const fresh = toTicket({
			...ticket,
			archived: false,
			started_at: null,
			closed_at: null,
			updated_by: '',
			archived_at: null,
			archived_by: '',
		})

		for (const key of ['startedAt', 'closedAt', 'updatedBy', 'archivedAt', 'archivedBy']) {
			expect(fresh).not.toHaveProperty(key)
		}
	})

	it('maps the entry audit fields', () => {
		expect(toEntry(entry)).toMatchObject({
			archived: true,
			updatedBy: 'ann@example.com',
			archivedAt: new Date('2026-12-02T10:00:00Z'),
			archivedBy: 'ann@example.com',
		})
	})

	it('marks an archived search hit', () => {
		expect(toSearchHit(hit).archived).toBe(true)
		expect(toSearchHit({ ...hit, archived: false })).not.toHaveProperty('archived')
	})
})
