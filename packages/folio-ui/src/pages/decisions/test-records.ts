import { DECISION_STATUS, type Decision, decisionRef } from '@thom/folio-domain/core/domain/decision'
import { userId } from '@thom/folio-domain/core/domain/project'

const aDecision = (number: number, overrides: Partial<Decision> = {}): Decision => ({
	id: `d${number}`,
	number,
	ref: decisionRef(number),
	slug: `decision-${number}`,
	status: DECISION_STATUS.PROPOSED,
	version: 1,
	content: {
		title: `Decision ${number}`,
		context: '',
		drivers: [],
		options: [
			{ key: 'a', text: 'Tree', pros: ['simple'], cons: [] },
			{ key: 'b', text: 'Graph', pros: [], cons: ['cycles'] },
		],
		chosen: 'b',
		outcome: 'Graph',
		why: 'Edges show blockers.',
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
	...overrides,
})

export { aDecision }
