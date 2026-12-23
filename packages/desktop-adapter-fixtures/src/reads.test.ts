import { describe, expect, it } from 'vitest'
import { createFixtureDecisions, DEMO_DECISIONS } from './decisions'
import { createFixtureEntries, DEMO_ENTRIES } from './entries'
import { createFixtureFeedback } from './feedback'
import { createFixtureInterviews } from './interviews'
import { settledCount } from '@thom/desktop-core/domain/interview'
import { createFixtureKnowledge, DEMO_KNOWLEDGE } from './knowledge'
import { createFixturePlans, DEMO_PLANS } from './plans'
import { createFixtureSearch } from './search'

describe('createFixturePlans', () => {
	it('lists only the plans of the project', () => {
		const plans = createFixturePlans()
		return expect(plans.list('folio')).resolves.toEqual({
			success: true,
			data: DEMO_PLANS.filter(plan => plan.projectId === 'folio'),
		})
	})
})

describe('createFixturePlans create', () => {
	it('adds a plan with a derived slug and project ticket', async () => {
		const plans = createFixturePlans()

		const created = await plans.create('folio', {
			title: 'Ship the app',
			goal: 'Everything reads',
			status: 'active',
			ticket: 'make-the-work-legible',
		})

		expect(created.success && created.data.slug).toBe('ship-the-app')
		expect(created.success && created.data.ticketId).toBe('make-the-work-legible')
		expect(created.success && (await plans.list('folio')).success).toBe(true)
	})
})

describe('createFixtureKnowledge create', () => {
	it('prepends a note with its tags', async () => {
		const knowledge = createFixtureKnowledge()

		const created = await knowledge.create({ title: 'Lock contention', body: 'Body', tags: ['bug'] })

		expect(created.success && created.data.slug).toBe('lock-contention')
		const listed = await knowledge.list()
		expect(listed.success && listed.data[0]?.title).toBe('Lock contention')
	})
})

describe('createFixtureDecisions', () => {
	it('filters by status', async () => {
		const decisions = createFixtureDecisions()

		const accepted = await decisions.list('folio', { status: 'accepted' })
		const proposed = await decisions.list('folio', { status: 'proposed' })

		expect(accepted.success && accepted.data.map(item => item.number)).toEqual([1])
		expect(proposed.success && proposed.data.map(item => item.number)).toEqual([2])
	})

	it('accepts a proposed decision and refuses a later change', async () => {
		const decisions = createFixtureDecisions()

		const accepted = await decisions.setStatus('folio', 2, 'accept')
		expect(accepted.success && accepted.data.status).toBe('accepted')

		expect(await decisions.setStatus('folio', 2, 'reject')).toEqual({ success: false, error: 'conflict' })
	})

	it('keeps one archived version for a revised decision', async () => {
		const versions = await createFixtureDecisions().versions('folio', 1)

		expect(versions.success && versions.data.map(version => version.version)).toEqual([1])
		expect(await createFixtureDecisions().versions('folio', 2)).toEqual({ success: true, data: [] })
	})

	it('opens a decision by number', async () => {
		const decision = await createFixtureDecisions().get('folio', 1)

		expect(decision.success && decision.data.reference).toBe('ADR-0001')
		expect(DEMO_DECISIONS.length).toBeGreaterThan(0)
	})
})

describe('createFixtureKnowledge', () => {
	it('keeps the structured bug fields of a note', async () => {
		const notes = await createFixtureKnowledge().list()

		expect(notes.success && notes.data[0]?.symptom).toBeTruthy()
		expect(notes.success && notes.data[0]?.errors.length).toBeGreaterThan(0)
		expect(DEMO_KNOWLEDGE[0]?.slug).toBe('stitch-branch-conflicts')
	})
})

describe('createFixtureEntries list', () => {
	it('filters by kind and ticket', async () => {
		const entries = createFixtureEntries()

		const logs = await entries.list('folio', { kind: 'log', ticket: 'how-dense-does-the-graph-get' })

		expect(logs.success && logs.data.every(entry => entry.kind === 'log')).toBe(true)
		expect(logs.success && logs.data.length).toBeGreaterThan(0)
		expect(DEMO_ENTRIES.some(entry => entry.kind === 'log')).toBe(true)
	})
})

describe('createFixtureEntries save', () => {
	it('replaces the body and keeps the entry listed', async () => {
		const entries = createFixtureEntries()

		const saved = await entries.save('folio', 'architecture', 'Rewritten')
		const listed = await entries.list('folio', { kind: 'doc' })

		expect(saved.success && saved.data.body).toBe('Rewritten')
		expect(listed.success && listed.data.find(entry => entry.slug === 'architecture')?.body).toBe('Rewritten')
	})
})

describe('createFixtureSearch', () => {
	it('finds entries and scopes by kind', async () => {
		const search = createFixtureSearch()

		const all = await search.query('pagination', {})
		const tickets = await search.query('pagination', { kind: 'ticket' })

		expect(all.success && all.data.some(hit => hit.kind === 'handoff')).toBe(true)
		expect(tickets.success && tickets.data.length).toBe(0)
	})

	it('is empty for a blank query', async () => {
		expect(await createFixtureSearch().query('  ', {})).toEqual({ success: true, data: [] })
	})
})

describe('createFixtureEntries creation', () => {
	it('creates a doc with a slug and lists it', async () => {
		const entries = createFixtureEntries()

		const created = await entries.create('folio', { kind: 'doc', title: 'Run book', body: 'Restart it.' })

		expect(created.success && created.data.slug).toBe('run-book')
		const listed = await entries.list('folio', { kind: 'doc' })
		expect(listed.success && listed.data.some(entry => entry.slug === 'run-book')).toBe(true)
	})
})

describe('createFixtureKnowledge update', () => {
	it('updates the title and tags', async () => {
		const knowledge = createFixtureKnowledge()

		const result = await knowledge.update('stitch-branch-conflicts', {
			title: 'Merging branches',
			body: 'Body',
			tags: ['git'],
		})

		expect(result.success && result.data.title).toBe('Merging branches')
		expect(result.success && result.data.tags).toEqual(['git'])
	})
})

describe('createFixturePlans update', () => {
	it('updates title, goal and status', async () => {
		const plans = createFixturePlans()

		const result = await plans.update('folio', 'make-the-work-legible', {
			title: 'Legibility',
			goal: 'Readable',
			status: 'done',
		})

		expect(result.success && result.data.title).toBe('Legibility')
		expect(result.success && result.data.status).toBe('done')
	})
})

describe('createFixtureDecisions revise', () => {
	it('revises content and bumps the version', async () => {
		const decisions = createFixtureDecisions()
		const before = await decisions.get('folio', 2)
		const version = before.success ? before.data.version : 0

		const result = await decisions.revise('folio', 2, {
			title: 'Revised',
			context: 'New context',
			chosen: 'a',
			outcome: '',
			why: '',
		})

		expect(result.success && result.data.title).toBe('Revised')
		expect(result.success && result.data.version).toBe(version + 1)
	})
})

describe('createFixtureFeedback actions', () => {
	it('links an issue', async () => {
		const feedback = createFixtureFeedback()

		const linked = await feedback.linkIssue('folio', 'fb-tree', 'tree-ticket')

		expect(linked.success && linked.data.ticketId).toBe('tree-ticket')
	})

	it('resolves and dismisses an item', async () => {
		const feedback = createFixtureFeedback()

		const resolved = await feedback.resolve('folio', 'fb-tree')
		expect(resolved.success && resolved.data.status).toBe('resolved')

		const dismissed = await feedback.dismiss('folio', 'fb-empty')
		expect(dismissed.success && dismissed.data.status).toBe('dismissed')
	})

	it('reopens a closed item', async () => {
		const feedback = createFixtureFeedback()

		const reopened = await feedback.reopen('folio', 'fb-empty')

		expect(reopened.success && reopened.data.status).toBe('open')
		expect((await feedback.reopen('folio', 'missing')).success).toBe(false)
	})
})

describe('createFixtureInterviews', () => {
	it('answers an open question by option and reports the settled count', async () => {
		const interviews = createFixtureInterviews()

		const answered = await interviews.answer('folio', 'how-dense', 'q2', { option: 'detail-tab' })

		expect(answered.success && answered.data.questions.find(question => question.id === 'q2')?.status).toBe('answered')
		expect(answered.success && settledCount(answered.data)).toBe(2)
	})

	it('skips a question and completes the interview', async () => {
		const interviews = createFixtureInterviews()

		const skipped = await interviews.skip('folio', 'how-dense', 'q3')
		expect(skipped.success && skipped.data.questions.find(question => question.id === 'q3')?.status).toBe('skipped')

		const completed = await interviews.complete('folio', 'how-dense')
		expect(completed.success && completed.data.status).toBe('completed')
	})

	it('refuses an answer with both an option and text', async () => {
		const result = await createFixtureInterviews().answer('folio', 'how-dense', 'q2', {
			option: 'detail-tab',
			text: 'both',
		})

		expect(result).toEqual({ success: false, error: 'conflict' })
	})
})
