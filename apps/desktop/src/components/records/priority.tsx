import type { Priority } from '@thom/desktop-core/domain/ticket'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import high from '_/assets/priority/high.svg?raw'
import low from '_/assets/priority/low.svg?raw'
import medium from '_/assets/priority/medium.svg?raw'
import { Icon } from '_/components/icon'

const GLYPHS: Record<Priority, string> = { low, medium, high }

const PriorityGlyph = (props: { readonly priority: Priority; readonly class?: string }) => {
	const content = useIntlayer('records')

	return (
		<Icon
			svg={GLYPHS[props.priority]}
			label={`${content.priorityLabel.value}: ${content.priorities[props.priority].value}`}
			class={cn('text-fg size-4', props.class)}
		/>
	)
}

const PriorityChip = (props: { readonly priority: Priority }) => {
	const content = useIntlayer('records')

	return (
		<span class='border-line text-fg bg-raised inline-flex items-center gap-1 rounded-[4px] border px-1.5 py-[3px] font-mono text-[11px]/4'>
			<Icon svg={GLYPHS[props.priority]} class='size-4' />
			{content.priorities[props.priority].value}
		</span>
	)
}

export { PriorityChip, PriorityGlyph }
