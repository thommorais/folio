import { describe, expect, it } from 'vitest'
import {
	applyDecisionForm,
	canReviseDecision,
	DECISION_STATUS,
	type Decision,
	decisionActions,
	decisionActivity,
	decisionForm,
	decisionRef,
	decisionSummary,
	isInForce,
} from './decision'
import { userId } from './project'

const aDecision = (status: Decision['status']): Decision => ({
	id: 'd1',
	number: 7,
	ref: 'ADR-0007',
	slug: 'tree-or-graph',
	status,
	version: 1,
	content: {
		title: 'Tree or graph',
		context: '',
		drivers: [],
		options: [],
		chosen: undefined,
		outcome: 'Graph',
		why: '',
		positive: [],
		negative: [],
		links: [],
	},
	issueId: undefined,
	interviewId: undefined,
	questionId: undefined,
	supersedes: undefined,
	supersededBy: undefined,
	decidedAt: undefined,
	createdBy: userId('u1'),
	createdAt: new Date('2026-11-20T10:00:00Z'),
	updatedAt: new Date('2026-11-20T10:00:00Z'),
})

describe('decisionRef', () => {
	it('pads the number to four digits', () => {
		expect(decisionRef(7)).toBe('ADR-0007')
		expect(decisionRef(12345)).toBe('ADR-12345')
	})
})

describe('decisionActions', () => {
	it('lets the creator accept or reject a proposed decision', () => {
		expect(decisionActions(aDecision(DECISION_STATUS.PROPOSED), userId('u1'))).toEqual([
			DECISION_STATUS.ACCEPTED,
			DECISION_STATUS.REJECTED,
		])
	})

	it('lets the creator deprecate an accepted decision', () => {
		expect(decisionActions(aDecision(DECISION_STATUS.ACCEPTED), userId('u1'))).toEqual([DECISION_STATUS.DEPRECATED])
	})

	it('gives nobody else an action', () => {
		expect(decisionActions(aDecision(DECISION_STATUS.PROPOSED), userId('u2'))).toEqual([])
		expect(decisionActions(aDecision(DECISION_STATUS.PROPOSED), undefined)).toEqual([])
	})

	it('gives no action on a final status', () => {
		for (const status of [DECISION_STATUS.REJECTED, DECISION_STATUS.DEPRECATED, DECISION_STATUS.SUPERSEDED]) {
			expect(decisionActions(aDecision(status), userId('u1'))).toEqual([])
		}
	})
})

describe('canReviseDecision', () => {
	it('allows a revision only while the decision is proposed', () => {
		expect(canReviseDecision(aDecision(DECISION_STATUS.PROPOSED))).toBe(true)
		for (const status of [
			DECISION_STATUS.ACCEPTED,
			DECISION_STATUS.REJECTED,
			DECISION_STATUS.DEPRECATED,
			DECISION_STATUS.SUPERSEDED,
		]) {
			expect(canReviseDecision(aDecision(status))).toBe(false)
		}
	})
})

describe('decision form', () => {
	const withOptions = (): Decision => ({
		...aDecision(DECISION_STATUS.PROPOSED),
		content: {
			...aDecision(DECISION_STATUS.PROPOSED).content,
			options: [
				{ key: 'a', text: 'Tree', pros: ['simple'], cons: [] },
				{ key: 'b', text: 'Graph', pros: [], cons: ['cycles'] },
			],
			chosen: 'b',
			drivers: ['show blockers'],
			links: ['https://example.test/spec'],
		},
	})

	it('fills the form from the content, one list item per line', () => {
		const form = decisionForm(withOptions().content)
		expect(form.drivers).toBe('show blockers')
		expect(form.links).toBe('https://example.test/spec')
		expect(form.chosen).toBe('b')
		expect(form.outcome).toBe('Graph')
	})

	it('turns the form back into content and keeps the options', () => {
		const content = withOptions().content
		const next = applyDecisionForm(content, {
			...decisionForm(content),
			title: '  Graph over tree  ',
			drivers: 'show blockers\n\n  keep one view  \n',
			positive: 'one view',
			negative: '',
			why: 'edges show blockers',
		})
		expect(next.title).toBe('Graph over tree')
		expect(next.drivers).toEqual(['show blockers', 'keep one view'])
		expect(next.positive).toEqual(['one view'])
		expect(next.negative).toEqual([])
		expect(next.options).toBe(content.options)
		expect(next.why).toBe('edges show blockers')
	})

	it('takes the outcome from the chosen option', () => {
		const content = withOptions().content
		const next = applyDecisionForm(content, { ...decisionForm(content), chosen: 'a', outcome: 'ignored' })
		expect(next.chosen).toBe('a')
		expect(next.outcome).toBe('Tree')
	})

	it('keeps a written outcome when no option is chosen', () => {
		const content = withOptions().content
		const next = applyDecisionForm(content, { ...decisionForm(content), chosen: '', outcome: ' A tree with links. ' })
		expect(next.chosen).toBeUndefined()
		expect(next.outcome).toBe('A tree with links.')
	})
})

describe('decisionSummary', () => {
	it('counts proposed, accepted, retired and rejected decisions', () => {
		const list = [
			DECISION_STATUS.PROPOSED,
			DECISION_STATUS.PROPOSED,
			DECISION_STATUS.ACCEPTED,
			DECISION_STATUS.SUPERSEDED,
			DECISION_STATUS.DEPRECATED,
			DECISION_STATUS.REJECTED,
		].map(aDecision)
		expect(decisionSummary(list)).toEqual({ proposed: 2, accepted: 1, retired: 2, rejected: 1 })
	})
})

describe('isInForce', () => {
	it('is true for a proposed or accepted decision only', () => {
		expect(isInForce(DECISION_STATUS.PROPOSED)).toBe(true)
		expect(isInForce(DECISION_STATUS.ACCEPTED)).toBe(true)
		expect(isInForce(DECISION_STATUS.REJECTED)).toBe(false)
		expect(isInForce(DECISION_STATUS.DEPRECATED)).toBe(false)
		expect(isInForce(DECISION_STATUS.SUPERSEDED)).toBe(false)
	})
})

describe('decisionActivity', () => {
	const version = (n: number, status: Decision['status'], author: string) => ({
		version: n,
		status,
		content: aDecision(status).content,
		author: userId(author),
		at: new Date(`2026-11-2${n}T10:00:00Z`),
	})

	it('names each version by what changed', () => {
		const activity = decisionActivity([
			version(1, DECISION_STATUS.PROPOSED, 'u1'),
			version(2, DECISION_STATUS.PROPOSED, 'u2'),
			version(3, DECISION_STATUS.ACCEPTED, 'u1'),
			version(4, DECISION_STATUS.SUPERSEDED, 'u3'),
		])
		expect(activity.map(entry => entry.label)).toEqual(['Proposed', 'Revised', 'Accepted', 'Superseded'])
		expect(activity[1]).toMatchObject({ version: 2, author: userId('u2'), at: new Date('2026-11-22T10:00:00Z') })
	})

	it('is empty without versions', () => {
		expect(decisionActivity([])).toEqual([])
	})
})
