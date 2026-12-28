import { dayOf, formatDay, localDay } from '@thom/desktop-core/domain/day'
import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { useUserName } from '_/app/use-user-name'
import { Calendar, User } from '_/assets/phosphor'
import { Icon } from '_/components/icon'

const TRIGGER =
	'text-muted hover:text-fg hover:bg-dim inline-flex h-6 items-center gap-1 px-1 font-mono text-[11px] disabled:opacity-60'
const INPUT = 'border-field text-fg h-6 border bg-transparent px-1.5 font-mono text-[11px]'

const InlineField = (props: {
	readonly type: 'text' | 'date'
	readonly icon: string
	readonly label: string
	readonly display: string
	readonly value: string
	readonly initial?: string
	readonly pending: boolean
	readonly suggestion?: { readonly label: string; readonly value: string }
	readonly onChange: (value: string) => void
}) => {
	const [editing, setEditing] = createSignal(false)
	let original = ''
	let initial = ''
	let typed = false
	const edit = () => {
		original = props.value
		initial = props.initial ?? props.value
		typed = false
		setEditing(true)
	}
	const save = (value: string) => {
		if (!editing()) return
		setEditing(false)
		if (value !== props.value) props.onChange(value)
	}
	const confirm = (input: HTMLInputElement) => {
		if (input.validity.badInput) return
		const value = input.value.trim()
		save(value === original ? props.value : value)
	}
	const leave = (input: HTMLInputElement) => {
		const value = input.value.trim()
		save(input.validity.badInput || (!typed && value === initial) ? props.value : value)
	}

	return (
		<Show
			when={editing()}
			fallback={
				<button
					type='button'
					aria-label={`${props.label}: ${props.display}`}
					class={TRIGGER}
					disabled={props.pending}
					onClick={edit}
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
					value={initial}
					maxlength={200}
					autocomplete='off'
					spellcheck={false}
					class={INPUT}
					onKeyDown={event => {
						if (event.key === 'Enter') {
							event.preventDefault()
							confirm(event.currentTarget)
						}
						if (/^\d$/.test(event.key)) typed = true
						if (event.key === 'Escape') {
							event.preventDefault()
							setEditing(false)
						}
					}}
					onBlur={event => leave(event.currentTarget)}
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
	const { clock } = useContainer()

	return (
		<InlineField
			type='date'
			icon={Calendar}
			label={content.dueDate.value}
			display={props.dueDate ? `${content.due.value} ${formatDay(props.dueDate)}` : content.noDueDate.value}
			value={props.dueDate ? dayOf(props.dueDate) : ''}
			initial={props.dueDate ? dayOf(props.dueDate) : localDay(clock.now())}
			pending={props.pending}
			suggestion={props.dueDate ? { label: content.clearDate.value, value: '' } : undefined}
			onChange={value => props.onChange(value)}
		/>
	)
}

export { AssigneeField, DueField }
