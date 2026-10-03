import { ISSUE_KIND, ISSUE_STATUS, ISSUE_STATUSES, isTerminal, type Issue, type IssueStatus } from './issue'

export type StatusChoice = {
	readonly status: IssueStatus
	readonly current: boolean
	readonly disabled: string | undefined
}

export type StatusContext = {
	readonly openDecisions?: number
	readonly unresolvedCycle?: number
}

const needsAnswer = (issue: Issue): boolean =>
	issue.wayfinder !== undefined && issue.wayfinder !== 'map' && issue.resolution.trim() === ''

const holdReason = (issue: Issue, status: IssueStatus, { openDecisions = 0, unresolvedCycle }: StatusContext): string | undefined => {
	if (issue.status === ISSUE_STATUS.CANCELLED) return 'A cancelled issue cannot be reopened.'

	if (status === ISSUE_STATUS.DONE && issue.wayfinder === 'map' && openDecisions > 0) {
		const noun = openDecisions === 1 ? 'decision is' : 'decisions are'
		return `${openDecisions} ${noun} still open on this map.`
	}

	if (isTerminal(status) && needsAnswer(issue)) {
		return `Record the answer to this ${issue.wayfinder} ticket first.`
	}

	if (isTerminal(status) && issue.kind === ISSUE_KIND.TICKET && unresolvedCycle !== undefined) {
		return `Resolve cycle ${unresolvedCycle} first. Closing a ticket needs a resolution on its current cycle.`
	}

	return undefined
}

export const statusChoices = (issue: Issue, context: StatusContext = {}): readonly StatusChoice[] =>
	ISSUE_STATUSES.map(status => {
		const current = status === issue.status

		return { status, current, disabled: current ? undefined : holdReason(issue, status, context) }
	})
