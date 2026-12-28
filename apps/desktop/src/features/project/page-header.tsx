import type { JSX } from '@solidjs/web'
import { Show } from 'solid-js'

type PageHeaderProps = {
	readonly title: string
	readonly hint?: JSX.Element
	readonly actions?: JSX.Element
	readonly class?: string
}

const PageHeader = (props: PageHeaderProps) => (
	<header
		data-tauri-drag-region
		class={`border-line flex h-12 shrink-0 items-center gap-3 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1.5rem)] ${props.class ?? ''}`}
	>
		<h1 class='text-strong text-[15px] font-semibold'>{props.title}</h1>
		<Show when={props.hint}>
			<span class='text-muted min-w-0 truncate text-xs'>{props.hint}</span>
		</Show>
		<span data-tauri-drag-region class='h-full flex-1' />
		<Show when={props.actions}>{props.actions}</Show>
	</header>
)

const PageScroll = (props: { readonly children: JSX.Element; readonly class?: string }) => (
	<div class='h-full overflow-y-auto'>
		<div
			class={`mx-auto flex w-full max-w-240 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16 ${props.class ?? ''}`}
		>
			{props.children}
		</div>
	</div>
)

export { PageHeader, PageScroll }
