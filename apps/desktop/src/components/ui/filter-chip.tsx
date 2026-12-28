import { X } from '_/assets/phosphor'
import { Icon } from '_/components/icon'

type FilterChipProps = {
	readonly name: string
	readonly value: string
	readonly removeLabel: string
	readonly onRemove: () => void
}

const FilterChip = (props: FilterChipProps) => (
	<span class='border-line bg-raised inline-flex items-center gap-1.5 rounded-[4px] border px-2 py-[3px] text-xs'>
		<span class='text-muted'>{props.name}</span>
		<span class='text-fg'>{props.value}</span>
		<button
			type='button'
			aria-label={props.removeLabel}
			title={props.removeLabel}
			class='text-muted hover:text-fg relative -mr-0.5 inline-flex before:absolute before:-inset-1.5'
			onClick={() => props.onRemove()}
		>
			<Icon svg={X} class='size-3' />
		</button>
	</span>
)

export { FilterChip }
