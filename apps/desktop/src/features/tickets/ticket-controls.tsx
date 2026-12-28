import { DropdownMenu } from '@journ/bloom-solid/dropdown-menu'
import { PRIORITIES, type Priority, TICKET_STATUSES, type TicketStatus } from '@thom/desktop-core/domain/ticket'
import { createSignal, For, Show, untrack } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import {
	Archive,
	BoxArrowUp as ArchiveRestore,
	Check,
	CaretDown as ChevronDown,
	DotsThree as Ellipsis,
	Pencil,
} from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { PriorityChip, PriorityGlyph } from '_/components/records/priority'
import { StatusBadge, StatusGlyph } from '_/components/records/status'

const TRIGGER = 'inline-flex items-center gap-0.5 disabled:opacity-60'

const StatusMenu = (props: {
	readonly status: TicketStatus
	readonly pending: boolean
	readonly onChange: (status: TicketStatus) => void
}) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')
	const [open, setOpen] = createSignal(false)
	const [confirming, setConfirming] = createSignal(false)

	return (
		<Show
			when={props.status !== 'cancelled'}
			fallback={
				<span title={content.cancelledFinal.value}>
					<StatusBadge status={props.status} />
				</span>
			}
		>
			<DropdownMenu.Root
				open={open()}
				onOpenChange={next => {
					setOpen(next)
					if (!next) setConfirming(false)
				}}
			>
				<DropdownMenu.Trigger class={TRIGGER} aria-label={content.changeStatus.value} disabled={props.pending}>
					<StatusBadge status={props.status} />
					<Icon svg={ChevronDown} class='text-muted size-3' />
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align='start' class='min-w-44'>
					<Show
						when={confirming()}
						fallback={
							<For each={TICKET_STATUSES}>
								{status => (
									<DropdownMenu.Item
										class='gap-2 text-[13px]'
										onSelect={event => {
											if (status === props.status) return
											if (status === 'cancelled') {
												event.preventDefault()
												setConfirming(true)
												return
											}
											props.onChange(status)
										}}
									>
										<StatusGlyph status={status} />
										{records.statuses[status].value}
										<Show when={status === props.status}>
											<Icon svg={Check} class='ms-auto size-3.5' />
										</Show>
									</DropdownMenu.Item>
								)}
							</For>
						}
					>
						<DropdownMenu.Label class='max-w-60 text-[13px] font-normal'>
							{content.cancelConfirm.value}
						</DropdownMenu.Label>
						<DropdownMenu.Item
							class='text-[13px]'
							onSelect={event => {
								event.preventDefault()
								setConfirming(false)
							}}
						>
							{content.keep.value}
						</DropdownMenu.Item>
						<DropdownMenu.Item class='text-red text-[13px]' onSelect={() => props.onChange('cancelled')}>
							{content.cancelTicket.value}
						</DropdownMenu.Item>
					</Show>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</Show>
	)
}

const PriorityMenu = (props: {
	readonly priority: Priority
	readonly pending: boolean
	readonly onChange: (priority: Priority) => void
}) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')

	return (
		<DropdownMenu.Root>
			<DropdownMenu.Trigger class={TRIGGER} aria-label={content.changePriority.value} disabled={props.pending}>
				<PriorityChip priority={props.priority} />
				<Icon svg={ChevronDown} class='text-muted size-3' />
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align='start' class='min-w-36'>
				<For each={[...PRIORITIES].reverse()}>
					{priority => (
						<DropdownMenu.Item
							class='gap-2 text-[13px]'
							onSelect={() => priority !== props.priority && props.onChange(priority)}
						>
							<PriorityGlyph priority={priority} />
							{records.priorities[priority].value}
							<Show when={priority === props.priority}>
								<Icon svg={Check} class='ms-auto size-3.5' />
							</Show>
						</DropdownMenu.Item>
					)}
				</For>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	)
}

const MoreActions = (props: {
	readonly archived: boolean
	readonly pending: boolean
	readonly onEditTitle: () => void
	readonly onArchive: (archived: boolean) => void
}) => {
	const content = useIntlayer('tickets')

	return (
		<DropdownMenu.Root>
			<DropdownMenu.Trigger
				aria-label={content.more.value}
				title={content.more.value}
				disabled={props.pending}
				class='text-muted hover:text-fg hover:bg-dim inline-flex size-7 shrink-0 items-center justify-center transition-colors disabled:opacity-35'
			>
				<Icon svg={Ellipsis} class='size-[15px]' />
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align='end' class='min-w-40'>
				<DropdownMenu.Item class='gap-2 text-[13px]' onSelect={() => props.onEditTitle()}>
					<Icon svg={Pencil} class='text-muted size-3.5' />
					{content.editTitle.value}
				</DropdownMenu.Item>
				<DropdownMenu.Item class='gap-2 text-[13px]' onSelect={() => props.onArchive(!props.archived)}>
					<Icon svg={props.archived ? ArchiveRestore : Archive} class='text-muted size-3.5' />
					{props.archived ? content.unarchive.value : content.archive.value}
				</DropdownMenu.Item>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	)
}

const TitleEditor = (props: {
	readonly title: string
	readonly onSave: (title: string) => void
	readonly onCancel: () => void
}) => {
	const content = useIntlayer('tickets')
	const initial = untrack(() => props.title)
	let done = false
	const finish = (input: HTMLInputElement) => {
		if (done) return
		done = true
		const next = input.value.trim()
		if (next === initial || next === props.title) props.onCancel()
		else props.onSave(next)
	}

	return (
		<input
			ref={element => queueMicrotask(() => element.select())}
			aria-label={content.titleField.value}
			value={initial}
			maxlength={200}
			spellcheck={false}
			class='border-field text-fg -mx-1.5 border bg-transparent px-1.5 text-[22px]/7 font-medium'
			onKeyDown={(event: KeyboardEvent & { readonly currentTarget: HTMLInputElement }) => {
				if (event.key === 'Enter') {
					event.preventDefault()
					finish(event.currentTarget)
				}
				if (event.key === 'Escape') {
					event.preventDefault()
					done = true
					props.onCancel()
				}
			}}
			onBlur={(event: FocusEvent & { readonly currentTarget: HTMLInputElement }) => finish(event.currentTarget)}
		/>
	)
}

export { MoreActions, PriorityMenu, StatusMenu, TitleEditor }
