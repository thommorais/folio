import type { JSX } from '@solidjs/web'
import { omit } from 'solid-js'
import { cn } from 'tailwind-variants'
import { Icon } from '_/components/icon'

type IconButtonProps = Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, 'children'> & {
	readonly label: string
	readonly icon: string
}

const IconButton = (props: IconButtonProps) => (
	<button
		type='button'
		{...omit(props, 'label', 'icon', 'class')}
		aria-label={props.label}
		title={props.title ?? props.label}
		class={cn(
			'text-muted hover:text-fg hover:bg-dim focus-visible:outline-fg inline-flex size-7 shrink-0 items-center justify-center transition-colors focus-visible:outline-1 disabled:opacity-35 disabled:hover:bg-transparent',
			props.class,
		)}
	>
		<Icon svg={props.icon} class='size-[15px]' />
	</button>
)

export { IconButton }
