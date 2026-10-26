import type { CheckState, RunOutcome } from '@thom/folio-domain/core/domain/verify-run'
import { stateLabel } from '@thom/folio-domain/core/domain/verify-run'
import { Badge, type BadgeColor } from '@thom/folio-ui/components/ui/badge'

const OUTCOME: Record<RunOutcome, { readonly label: string; readonly color: BadgeColor }> = {
	lost: { label: 'Lost', color: 'muted' },
	running: { label: 'Running', color: 'active' },
	failed: { label: 'Failed', color: 'destructive' },
	passed: { label: 'Passed', color: 'neutral' },
}

const CHECK_COLOR: Partial<Record<CheckState, BadgeColor>> = {
	pass: 'neutral',
	fail: 'destructive',
	running: 'active',
}

const RunBadge = ({ outcome }: { readonly outcome: RunOutcome }) => (
	<Badge color={OUTCOME[outcome].color}>{OUTCOME[outcome].label}</Badge>
)

const CheckBadge = ({ state }: { readonly state: CheckState }) => (
	<Badge color={CHECK_COLOR[state] ?? 'muted'}>{stateLabel(state)}</Badge>
)

export { CheckBadge, RunBadge }
