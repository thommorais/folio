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
	'text-fg hover:bg-dim flex h-7.5 shrink-0 items-center justify-between gap-2 px-2 text-[13px]/4'

const ACTIVE_PREFIX = 'data-active:bg-dim'
const ACTIVE_EXACT = 'aria-[current=page]:bg-dim'

const NavItem = (props: NavItemProps) => (
	<a href={props.href} class={cn(ITEM, props.exact ? ACTIVE_EXACT : ACTIVE_PREFIX)}>
		<span class='flex min-w-0 items-center gap-2'>
			<Icon svg={props.icon} class='text-muted size-4' />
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
