import type { JSX } from '@solidjs/web'
import { Show } from 'solid-js'

type SectionHeadingProps = {
	readonly title: JSX.Element
	readonly hint?: JSX.Element
	readonly id?: string
	readonly class?: string
}

const SectionHeading = (props: SectionHeadingProps) => (
	<div class={`flex items-center gap-2 pb-2 ${props.class ?? ''}`}>
		<h2 id={props.id} class='text-strong text-[15px] font-semibold'>
			{props.title}
		</h2>
		<Show when={props.hint}>
			<span class='text-muted font-mono text-[11px]'>{props.hint}</span>
		</Show>
	</div>
)

export { SectionHeading }
