import type { JSX } from '@solidjs/web'
import { cn } from 'tailwind-variants'

const TagChip = (props: JSX.HTMLAttributes<HTMLSpanElement>) => (
	<span
		{...props}
		class={cn('border-line text-muted inline-flex items-center border px-1.5 py-0.5 font-mono text-[11px]/4', props.class)}
	/>
)

export { TagChip }
