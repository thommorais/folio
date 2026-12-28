import type { TicketStatus } from '@thom/desktop-core/domain/ticket'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import {
	CheckCircleThin as CircleCheck,
	RadioButton as CircleDot,
	WarningCircle as CircleExclamationPoint,
	PauseCircle as CirclePause,
	Circle,
	XCircle as CircleX,
} from '_/assets/phosphor'
import { Icon } from '_/components/icon'

const GLYPHS: Record<TicketStatus, { readonly svg: string; readonly color: string }> = {
	open: { svg: Circle, color: 'text-muted' },
	in_progress: { svg: CircleDot, color: 'text-amber' },
	blocked: { svg: CircleExclamationPoint, color: 'text-red' },
	pending: { svg: CirclePause, color: 'text-pending' },
	done: { svg: CircleCheck, color: 'text-mint' },
	cancelled: { svg: CircleX, color: 'text-faint' },
}

const BADGES: Record<TicketStatus, string> = {
	open: 'bg-wash-open text-fg',
	in_progress: 'bg-wash-progress text-text-progress',
	blocked: 'bg-wash-blocked text-text-blocked',
	pending: 'bg-wash-pending text-text-pending',
	done: 'bg-wash-done text-text-done',
	cancelled: 'bg-wash-cancelled text-fg',
}

const StatusGlyph = (props: { readonly status: TicketStatus; readonly class?: string }) => {
	const content = useIntlayer('records')

	return (
		<Icon
			svg={GLYPHS[props.status].svg}
			label={content.statuses[props.status].value}
			class={cn('size-4', GLYPHS[props.status].color, props.class)}
		/>
	)
}

const StatusBadge = (props: { readonly status: TicketStatus }) => {
	const content = useIntlayer('records')

	return (
		<span
			class={cn(
				'rounded-[4px] inline-flex items-center gap-1.5 px-2 py-[3px] font-mono text-[11px]/4',
				BADGES[props.status],
			)}
		>
			<Icon svg={GLYPHS[props.status].svg} class={cn('size-[13px]', GLYPHS[props.status].color)} />
			{content.statuses[props.status].value}
		</span>
	)
}

export { StatusBadge, StatusGlyph }
