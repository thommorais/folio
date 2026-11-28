import { Badge, type BadgeColor } from '@thom/folio-ui/components/ui/badge'
import { DECISION_STATUS, type DecisionStatus } from '@thom/folio-domain/core/domain/decision'

const COLORS: Record<DecisionStatus, BadgeColor> = {
	[DECISION_STATUS.PROPOSED]: 'sky',
	[DECISION_STATUS.ACCEPTED]: 'mint',
	[DECISION_STATUS.REJECTED]: 'destructive',
	[DECISION_STATUS.DEPRECATED]: 'muted',
	[DECISION_STATUS.SUPERSEDED]: 'muted',
}

const LABELS: Record<DecisionStatus, string> = {
	[DECISION_STATUS.PROPOSED]: 'Proposed',
	[DECISION_STATUS.ACCEPTED]: 'Accepted',
	[DECISION_STATUS.REJECTED]: 'Rejected',
	[DECISION_STATUS.DEPRECATED]: 'Deprecated',
	[DECISION_STATUS.SUPERSEDED]: 'Superseded',
}

const DecisionStatusBadge = ({ status }: { readonly status: DecisionStatus }) => (
	<Badge color={COLORS[status]}>{LABELS[status]}</Badge>
)

const shortDate = new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short', year: 'numeric' })

const dateTime = new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })

export { dateTime, DecisionStatusBadge, LABELS as DECISION_LABELS, shortDate }
