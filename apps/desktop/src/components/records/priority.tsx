import type { Priority } from '@thom/desktop-core/domain/ticket'
import { SignalHigh, SignalLow, SignalMedium } from 'lucide-static'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { Icon } from '_/components/icon'

const GLYPHS: Record<Priority, { readonly svg: string; readonly color: string }> = {
	high: { svg: SignalHigh, color: 'text-fg' },
	medium: { svg: SignalMedium, color: 'text-muted' },
	low: { svg: SignalLow, color: 'text-muted' },
}

const PriorityGlyph = (props: { readonly priority: Priority; readonly class?: string }) => {
	const content = useIntlayer('records')

	return (
		<Icon
			svg={GLYPHS[props.priority].svg}
			label={`${content.priorityLabel.value}: ${content.priorities[props.priority].value}`}
			class={cn('size-4', GLYPHS[props.priority].color, props.class)}
		/>
	)
}

const PriorityChip = (props: { readonly priority: Priority }) => {
	const content = useIntlayer('records')

	return (
		<span class='border-line text-fg inline-flex items-center gap-1 border px-1.5 py-[3px] font-mono text-[11px]/4'>
			<Icon svg={GLYPHS[props.priority].svg} class={cn('size-4', GLYPHS[props.priority].color)} />
			{content.priorities[props.priority].value}
		</span>
	)
}

export { PriorityChip, PriorityGlyph }
