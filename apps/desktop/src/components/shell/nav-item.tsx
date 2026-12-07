import type { JSX } from '@solidjs/web'
import { Show } from 'solid-js'
import { cn } from 'tailwind-variants'
import { Icon } from '_/components/icon'

type NavItemProps = {
	readonly href: string
	readonly icon: string
	readonly label: string
	readonly meta?: JSX.Element
	readonly metaLabel?: string
	readonly exact?: boolean
}

const ITEM =
	'text-fg hover:bg-dim flex items-center justify-between gap-2 border border-transparent px-2 py-1.5 text-[13px]/4'

const ACTIVE_PREFIX = 'data-active:border-line'
const ACTIVE_EXACT = 'aria-[current=page]:border-line'

const NavItem = (props: NavItemProps) => (
	<a href={props.href} class={cn(ITEM, props.exact ? ACTIVE_EXACT : ACTIVE_PREFIX)}>
		<span class='flex min-w-0 items-center gap-2'>
			<Icon svg={props.icon} class='text-muted size-[15px]' />
			<span class='truncate'>{props.label}</span>
		</span>
		<Show when={props.meta}>
			<span class='text-muted font-mono text-[11px]' aria-label={props.metaLabel}>
				{props.meta}
			</span>
		</Show>
	</a>
)

export { NavItem }
