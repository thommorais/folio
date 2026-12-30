import { describe, expect, it } from 'vitest'
import { type EntryDto, toEntry } from './dto'

const dto: EntryDto = {
	id: 'e1',
	project_id: 'folio',
	ticket_id: 't1',
	plan_id: null,
	kind: 'log',
	slug: null,
	title: '',
	body: '',
	branch: '',
	pr: '',
	external_ref: '',
	outcome: null,
	verify: null,
	created_by: '',
	tags: [],
	created_at: '2026-12-05T10:00:00Z',
	updated_at: '2026-12-05T10:00:00Z',
	updated_by: '',
	archived: false,
	archived_at: null,
	archived_by: '',
}

describe('toEntry', () => {
	it('keeps the counts of a verify run and leaves them out otherwise', () => {
		expect(toEntry({ ...dto, verify: { run_id: 'run1', passed: 3, failed: 1 } }).verify).toEqual({
			runId: 'run1',
			passed: 3,
			failed: 1,
		})
		expect(toEntry(dto).verify).toBeUndefined()
	})
})
