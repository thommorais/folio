import { ISSUE_STATUS, ISSUE_STATUSES, isTerminal, type Issue, type IssueStatus } from './issue'

export type StatusChoice = {
	readonly status: IssueStatus
	readonly current: boolean
	readonly disabled: string | undefined
}

const needsAnswer = (issue: Issue): boolean =>
	issue.wayfinder !== undefined && issue.wayfinder !== 'map' && issue.resolution.trim() === ''

export const statusChoices = (issue: Issue, openDecisions = 0): readonly StatusChoice[] =>
	ISSUE_STATUSES.map(status => {
		const current = status === issue.status

		if (current) return { status, current, disabled: undefined }

		if (issue.status === ISSUE_STATUS.CANCELLED) {
			return { status, current, disabled: 'A cancelled issue cannot be reopened.' }
		}

		if (status === ISSUE_STATUS.DONE && issue.wayfinder === 'map' && openDecisions > 0) {
			const noun = openDecisions === 1 ? 'decision is' : 'decisions are'
			return { status, current, disabled: `${openDecisions} ${noun} still open on this map.` }
		}

		if (isTerminal(status) && needsAnswer(issue)) {
			return { status, current, disabled: `Record the answer to this ${issue.wayfinder} ticket first.` }
		}

		return { status, current, disabled: undefined }
	})
