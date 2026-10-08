import type { IssueStatus } from '_/core/domain/issue'

const ISSUE_STATUS_LABELS: Record<IssueStatus, string> = {
	open: 'Open',
	in_progress: 'In progress',
	blocked: 'Blocked',
	pending: 'Pending',
	done: 'Done',
	cancelled: 'Cancelled',
}

export { ISSUE_STATUS_LABELS }
