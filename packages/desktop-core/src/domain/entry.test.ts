import { describe, expect, it } from 'vitest'
import { type Entry, entryHeadline, groupEntriesByDay, latestVerifyRun } from './entry'

const entry = (id: string, overrides: Partial<Entry> = {}): Entry => ({
	id,
	projectId: 'folio',
	kind: 'log',
	title: '',
	body: '',
	branch: '',
	pr: '',
	createdBy: '',
	tags: [],
	createdAt: new Date('2026-12-05T10:00:00'),
	updatedAt: new Date('2026-12-05T10:00:00'),
	...overrides,
})

describe('entryHeadline', () => {
	it('uses the title when there is one', () => {
		expect(entryHeadline(entry('a', { title: 'Search landed', body: 'Body' }))).toBe('Search landed')
	})

	it('uses the first non-empty body line without its markdown heading marks', () => {
		expect(entryHeadline(entry('a', { body: '\n\n## Next: fix the test\nmore' }))).toBe('Next: fix the test')
	})

	it('is empty when the entry has no text', () => {
		expect(entryHeadline(entry('a'))).toBe('')
	})
})

describe('groupEntriesByDay', () => {
	it('groups entries by local calendar day and keeps their order', () => {
		const groups = groupEntriesByDay([
			entry('late', { createdAt: new Date('2026-12-05T18:00:00') }),
			entry('early', { createdAt: new Date('2026-12-05T08:00:00') }),
			entry('before', { createdAt: new Date('2026-12-04T22:00:00') }),
		])

		expect(groups.map(group => [group.day, group.entries.map(item => item.id)])).toEqual([
			['2026-12-05', ['late', 'early']],
			['2026-12-04', ['before']],
		])
		expect(groups[1]?.date).toEqual(new Date('2026-12-04T22:00:00'))
	})
})

describe('latestVerifyRun', () => {
	const run = (runId: string, at: string) => ({ verify: { runId, passed: 3, failed: 0 }, createdAt: new Date(at) })

	it('takes the newest run whatever the order of the entries', () => {
		const entries = [
			entry('a', run('run1', '2026-12-05T10:00:00')),
			entry('b', run('run2', '2026-12-06T10:00:00')),
			entry('c', { createdAt: new Date('2026-12-07T10:00:00') }),
		]

		expect(latestVerifyRun(entries)).toEqual({
			runId: 'run2',
			passed: 3,
			failed: 0,
			at: new Date('2026-12-06T10:00:00'),
		})
	})

	it('leaves out archived logs and is empty without a run', () => {
		expect(latestVerifyRun([entry('a', { ...run('run1', '2026-12-05T10:00:00'), archived: true })])).toBeUndefined()
		expect(latestVerifyRun([entry('b')])).toBeUndefined()
	})
})
