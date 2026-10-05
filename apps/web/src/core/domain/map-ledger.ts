import type { Issue } from './issue'
import { ISSUE_KIND, ISSUE_STATUS } from './issue'

export type Ledger = {
	readonly decided: readonly Issue[]
	readonly outOfScope: readonly Issue[]
}

const oldestFirst = (a: Issue, b: Issue): number => a.createdAt.getTime() - b.createdAt.getTime()

const decisions = (children: readonly Issue[]): readonly Issue[] => children.filter(child => child.kind === ISSUE_KIND.TICKET)

export const mapLedger = (children: readonly Issue[]): Ledger => {
	const tickets = decisions(children)

	return {
		decided: tickets.filter(child => child.status === ISSUE_STATUS.DONE).sort(oldestFirst),
		outOfScope: tickets.filter(child => child.status === ISSUE_STATUS.CANCELLED).sort(oldestFirst),
	}
}
