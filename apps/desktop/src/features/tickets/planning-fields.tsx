import { dayOf, formatDay } from '@thom/desktop-core/domain/day'
import { Calendar, User } from 'lucide-static'
import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useUserName } from '_/app/use-user-name'
import { Icon } from '_/components/icon'

const TRIGGER =
	'text-muted hover:text-fg hover:bg-dim focus-visible:outline-fg inline-flex h-6 items-center gap-1 px-1 font-mono text-[11px] outline-none focus-visible:outline-1 disabled:opacity-60'
const INPUT = 'border-line text-fg focus:border-fg h-6 border bg-transparent px-1.5 font-mono text-[11px] outline-none'

const InlineField = (props: {
	readonly type: 'text' | 'date'
	readonly icon: string
	readonly label: string
	readonly display: string
	readonly value: string
	readonly pending: boolean
	readonly suggestion?: { readonly label: string; readonly value: string }
	readonly onChange: (value: string) => void
}) => {
	const [editing, setEditing] = createSignal(false)
	const save = (value: string) => {
		if (!editing()) return
		setEditing(false)
		if (value !== props.value) props.onChange(value)
	}
	const finish = (input: HTMLInputElement) => save(input.validity.badInput ? props.value : input.value.trim())

	return (
		<Show
			when={editing()}
			fallback={
				<button
					type='button'
					aria-label={`${props.label}: ${props.display}`}
					class={TRIGGER}
					disabled={props.pending}
					onClick={() => setEditing(true)}
				>
					<Icon svg={props.icon} class='size-3' />
					{props.display}
				</button>
			}
		>
			<span class='inline-flex items-center gap-1'>
				<input
					ref={element => queueMicrotask(() => element.focus())}
					type={props.type}
					aria-label={props.label}
					value={props.value}
					maxlength={200}
					autocomplete='off'
					spellcheck={false}
					class={INPUT}
					onKeyDown={event => {
						if (event.key === 'Enter') {
							event.preventDefault()
							finish(event.currentTarget)
						}
						if (event.key === 'Escape') {
							event.preventDefault()
							setEditing(false)
						}
					}}
					onBlur={event => finish(event.currentTarget)}
				/>
				<Show when={props.suggestion}>
					{suggestion => (
						<button
							type='button'
							class={TRIGGER}
							onMouseDown={event => event.preventDefault()}
							onClick={() => save(suggestion().value)}
						>
							{suggestion().label}
						</button>
					)}
				</Show>
			</span>
		</Show>
	)
}

const AssigneeField = (props: {
	readonly assignee: string
	readonly pending: boolean
	readonly onChange: (assignee: string) => void
}) => {
	const content = useIntlayer('tickets')
	const user = useUserName()
	const suggestion = () =>
		user() === '' || user() === props.assignee ? undefined : { label: content.assignToMe.value, value: user() }

	return (
		<InlineField
			type='text'
			icon={User}
			label={content.assignee.value}
			display={props.assignee || content.unassigned.value}
			value={props.assignee}
			pending={props.pending}
			suggestion={suggestion()}
			onChange={value => props.onChange(value)}
		/>
	)
}

const DueField = (props: {
	readonly dueDate?: Date
	readonly pending: boolean
	readonly onChange: (dueDate: string) => void
}) => {
	const content = useIntlayer('tickets')

	return (
		<InlineField
			type='date'
			icon={Calendar}
			label={content.dueDate.value}
			display={props.dueDate ? `${content.due.value} ${formatDay(props.dueDate)}` : content.noDueDate.value}
			value={props.dueDate ? dayOf(props.dueDate) : ''}
			pending={props.pending}
			onChange={value => props.onChange(value)}
		/>
	)
}

export { AssigneeField, DueField }
