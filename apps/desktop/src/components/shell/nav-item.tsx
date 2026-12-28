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
	'rounded-[5px] text-muted hover:text-fg hover:bg-dim flex h-7.5 shrink-0 items-center justify-between gap-2 px-2 text-[13px]/4'

const ACTIVE_PREFIX =
	'data-active:bg-dim data-active:text-strong data-active:font-medium data-active:[&_[data-nav-icon]]:text-accent'
const ACTIVE_EXACT =
	'aria-[current=page]:bg-dim aria-[current=page]:text-strong aria-[current=page]:font-medium aria-[current=page]:[&_[data-nav-icon]]:text-accent'

const NavItem = (props: NavItemProps) => (
	<a href={props.href} class={cn(ITEM, props.exact ? ACTIVE_EXACT : ACTIVE_PREFIX)}>
		<span class='flex min-w-0 items-center gap-2'>
			<span data-nav-icon class='text-icon inline-flex'>
				<Icon svg={props.icon} class='size-4' />
			</span>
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
