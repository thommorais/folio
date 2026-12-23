import { For, Show } from 'solid-js'
import { cn } from 'tailwind-variants'

type Option<Value extends string> = {
	readonly value: Value
	readonly label: string
	readonly count?: number
}

type OptionSwitchProps<Value extends string> = {
	readonly options: readonly Option<Value>[]
	readonly value: Value
	readonly onChange: (value: Value) => void
	readonly class?: string
}

const OptionSwitch = <Value extends string>(props: OptionSwitchProps<Value>) => (
	<div role='group' class={cn('bg-dim flex shrink-0 items-stretch gap-0.5 p-0.5', props.class)}>
		<For each={props.options} keyed={option => option.value}>
			{option => (
				<button
					type='button'
					aria-label={option().label}
					aria-pressed={props.value === option().value ? 'true' : 'false'}
					class='text-muted hover:text-fg aria-pressed:bg-canvas aria-pressed:text-fg aria-pressed:border-fg flex flex-1 items-center justify-center gap-1 border-b-[1.5px] border-transparent px-2.5 py-0.5 text-[13px]/5 whitespace-nowrap transition-colors duration-120'
					onClick={() => props.onChange(option().value)}
				>
					{option().label}
					<Show when={option().count !== undefined}>
						<span class='font-mono text-[11px]'>{String(option().count)}</span>
					</Show>
				</button>
			)}
		</For>
	</div>
)

export { OptionSwitch }
