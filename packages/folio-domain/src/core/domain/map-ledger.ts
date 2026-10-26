import type { Issue } from './issue'
import { ISSUE_STATUS } from './issue'

type Ledger = {
	readonly decided: readonly Issue[]
	readonly outOfScope: readonly Issue[]
}

const oldestFirst = (a: Issue, b: Issue): number => a.createdAt.getTime() - b.createdAt.getTime()

const mapLedger = (children: readonly Issue[]): Ledger => {
	return {
		decided: children.filter(child => child.status === ISSUE_STATUS.DONE).sort(oldestFirst),
		outOfScope: children.filter(child => child.status === ISSUE_STATUS.CANCELLED).sort(oldestFirst),
	}
}

export { mapLedger }
export type { Ledger }
