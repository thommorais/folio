import type { JSX } from '@solidjs/web'
import { cn } from 'tailwind-variants'

const Keycap = (props: JSX.HTMLAttributes<HTMLElement>) => (
	<kbd
		{...props}
		class={cn(
			'border-line text-muted rounded-[4px] bg-raised inline-flex items-center border px-[5px] py-px font-mono text-[11px]/4',
			props.class,
		)}
	/>
)

const Hint = (props: { readonly keys: string; readonly label: string }) => (
	<span class='flex items-center gap-1'>
		<Keycap>{props.keys}</Keycap>
		<span class='text-muted text-[11px]'>{props.label}</span>
	</span>
)

export { Hint, Keycap }
