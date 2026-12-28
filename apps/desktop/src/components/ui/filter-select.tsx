import type { JSX } from '@solidjs/web'
import { CaretDown } from '_/assets/phosphor'
import { Icon } from '_/components/icon'

type FilterSelectProps = {
	readonly name: string
	readonly value: string
	readonly valueLabel: string
	readonly onChange: (value: string) => void
	readonly children: JSX.Element
}

const FilterSelect = (props: FilterSelectProps) => (
	<span class='border-line bg-raised hover:bg-dim has-focus-visible:outline-blue relative inline-flex max-w-56 items-center gap-1.5 rounded-[5px] border px-2 py-[3px] text-xs has-focus-visible:outline-2'>
		<span aria-hidden='true' class='text-muted shrink-0'>
			{props.name}
		</span>
		<span aria-hidden='true' class='text-fg truncate'>
			{props.valueLabel}
		</span>
		<Icon svg={CaretDown} class='text-muted size-3' />
		<select
			aria-label={props.name}
			value={props.value}
			class='absolute inset-0 size-full cursor-default opacity-0'
			onChange={event => props.onChange(event.currentTarget.value)}
		>
			{props.children}
		</select>
	</span>
)

export { FilterSelect }
