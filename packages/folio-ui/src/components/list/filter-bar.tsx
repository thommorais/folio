import { cn } from '@thom/libs/cn'
import { DropdownMenu } from '@thom/folio-ui/components/ui/dropdown-menu'
import { useRef, useState } from 'react'
import { ClearIcon, FilterIcon, SearchIcon } from './icons'
import { useTypeToSearch } from './type-to-search'

const FILTER_KEY = {
	STATUSES: 'statuses',
	PLAN_STATUSES: 'planStatuses',
	PRIORITY: 'priority',
	TAGS: 'tags',
	KINDS: 'kinds',
	TYPES: 'types',
	TICKET: 'ticket',
	PLAN: 'plan',
	ARCHIVED: 'archived',
} as const

const FilterMenuItem = ({ label, children }: { readonly label: string; readonly children: React.ReactNode }) => (
	<DropdownMenu.Group>
		<DropdownMenu.Sub>
			<DropdownMenu.SubTrigger>
				<span>{label}</span>
			</DropdownMenu.SubTrigger>
			<DropdownMenu.SubContent sideOffset={14} alignOffset={-4} className='p-0'>
				{children}
			</DropdownMenu.SubContent>
		</DropdownMenu.Sub>
	</DropdownMenu.Group>
)

const FilterCheckboxItem = ({
	label,
	checked,
	onCheckedChange,
}: {
	readonly label: string
	readonly checked: boolean
	readonly onCheckedChange: () => void
}) => (
	<DropdownMenu.CheckboxItem
		checked={checked}
		onCheckedChange={onCheckedChange}
		// Selecting closes the menu by default, which would end a multi-select
		// after the first choice.
		onSelect={event => {
			event.preventDefault()
		}}
	>
		{label}
	</DropdownMenu.CheckboxItem>
)

const Chip = ({ label, onRemove }: { readonly label: string; readonly onRemove: () => void }) => (
	<button
		type='button'
		onClick={onRemove}
		aria-label={`Remove filter ${label}`}
		className='bg-secondary text-dim hover:text-foreground focus-visible:text-foreground group flex h-9 max-w-full items-center gap-1 px-2 text-sm font-normal transition-colors'
	>
		<ClearIcon className='size-4 shrink-0 scale-90 opacity-0 transition-[opacity,scale] duration-150 group-hover:scale-100 group-hover:opacity-100 group-focus-visible:scale-100 group-focus-visible:opacity-100' />
		<span className='truncate'>{label}</span>
	</button>
)

const toggle = <T,>(values: readonly T[] | undefined, value: T): readonly T[] | undefined => {
	const current = values ?? []
	const next = current.includes(value) ? current.filter(entry => entry !== value) : [...current, value]

	return next.length > 0 ? next : undefined
}

type ActiveFilter = {
	readonly key: string
	readonly label: string
	readonly onRemove: () => void
}

const chipPerValue = <T extends string>(
	key: string,
	values: readonly T[] | undefined,
	label: (value: T) => string,
	onChange: (next: readonly T[] | undefined) => void,
): readonly ActiveFilter[] =>
	(values ?? []).map(value => ({
		key: `${key}-${value}`,
		label: label(value),
		onRemove: () => {
			onChange(toggle(values, value))
		},
	}))

type Props = {
	readonly placeholder: string
	readonly term: string | undefined
	readonly onSearch: (term: string | undefined) => void
	readonly chips: readonly ActiveFilter[]
	readonly children?: React.ReactNode
	readonly trailing?: React.ReactNode
}

const FilterBar = ({ placeholder, term, onSearch, chips, children, trailing }: Props) => {
	const [draft, setDraft] = useState(term ?? '')
	const input = useRef<HTMLInputElement>(null)

	useTypeToSearch(input, text => setDraft(current => current + text))

	return (
		<DropdownMenu.Root>
			<div className='flex flex-wrap items-center gap-2'>
				<form
					className='relative w-full sm:w-auto'
					onSubmit={event => {
						event.preventDefault()
						onSearch(draft === '' ? undefined : draft)
					}}
				>
					<span className='text-dim pointer-events-none absolute top-2.5 left-3'>
						<SearchIcon />
					</span>

					<input
						ref={input}
						value={draft}
						onChange={event => {
							setDraft(event.target.value)
							if (event.target.value === '') {
								onSearch(undefined)
							}
						}}
						placeholder={placeholder}
						autoComplete='off'
						autoCapitalize='none'
						autoCorrect='off'
						spellCheck={false}
						className='border-border h-9 w-full border bg-transparent pr-9 pl-9 text-base sm:w-[320px] sm:text-sm'
					/>

					{children !== undefined && (
						<DropdownMenu.Trigger asChild>
							<button
								type='button'
								aria-label='Filters'
								className={cn(
									'absolute top-0 right-0 z-10 flex size-9 items-center justify-center opacity-50 transition-opacity duration-150 hover:opacity-100 focus-visible:opacity-100',
									chips.length > 0 && 'opacity-100',
								)}
							>
								<FilterIcon />
							</button>
						</DropdownMenu.Trigger>
					)}
				</form>

				{chips.map(chip => (
					<Chip key={chip.key} label={chip.label} onRemove={chip.onRemove} />
				))}

				{trailing !== undefined && <div className='ml-auto'>{trailing}</div>}
			</div>

			{children !== undefined && (
				<DropdownMenu.Content className='w-[220px]' align='end' sideOffset={19} alignOffset={-11} side='bottom'>
					{children}
				</DropdownMenu.Content>
			)}
		</DropdownMenu.Root>
	)
}

export { chipPerValue, FILTER_KEY, FilterBar, FilterCheckboxItem, FilterMenuItem, toggle, type ActiveFilter }
