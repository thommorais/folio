import { PRIORITIES, type Priority, SIZES, type Size, type Ticket } from '@thom/desktop-core/domain/ticket'
import { localDay } from '@thom/desktop-core/domain/day'
import type { TicketDraft, TicketsError } from '@thom/desktop-core/ports/tickets'
import { CornerDownRight, Plus, X } from 'lucide-static'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { useUserName } from '_/app/use-user-name'
import { Icon } from '_/components/icon'

type NewTicketDialogProps = {
	readonly open: boolean
	readonly onOpenChange: (open: boolean) => void
	readonly projectName: string
	readonly parent?: Ticket
	readonly onClearParent: () => void
	readonly onCreate: (draft: TicketDraft) => Promise<TicketsError | undefined>
}

const FIELD = 'border-line text-fg focus:border-fg w-full border bg-transparent px-2 text-[13px] outline-none'
const LABEL = 'text-muted text-xs'

const NewTicketForm = (props: Omit<NewTicketDialogProps, 'open'>) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')
	const user = useUserName()
	const [title, setTitle] = createSignal('')
	const [body, setBody] = createSignal('')
	const [priority, setPriority] = createSignal<Priority>('medium')
	const [size, setSize] = createSignal<Size>()
	const [tags, setTags] = createSignal('')
	const [note, setNote] = createSignal('')
	const [assignee, setAssignee] = createSignal('')
	const { clock } = useContainer()
	const [dueDate, setDueDate] = createSignal<string>()
	const [missingTitle, setMissingTitle] = createSignal(false)
	const [error, setError] = createSignal<TicketsError>()
	const [pending, setPending] = createSignal(false)
	let titleField: HTMLInputElement | undefined

	const submit = async () => {
		if (title().trim() === '') {
			setMissingTitle(true)
			titleField?.focus()
			return
		}
		setPending(true)
		setError(undefined)
		const failure = await props.onCreate({
			title: title().trim(),
			body: body(),
			priority: priority(),
			...(size() === undefined ? {} : { size: size() }),
			...(props.parent === undefined ? {} : { parent: props.parent.slug }),
			tags: tags()
				.split(',')
				.map(tag => tag.trim())
				.filter(tag => tag !== ''),
			note: note().trim(),
			assignee: assignee().trim(),
			dueDate: dueDate() ?? '',
		})
		setPending(false)
		if (failure) setError(failure)
	}

	return (
		<form
			novalidate
			class='flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4'
			onSubmit={event => {
				event.preventDefault()
				void submit()
			}}
			onKeyDown={event => {
				if ((event.metaKey || event.ctrlKey) && event.key === 'Enter') {
					event.preventDefault()
					void submit()
				}
			}}
		>
			<div class='flex flex-col gap-1.5'>
				<label class={LABEL} for='ticket-title'>
					{content.draft.title.value}
				</label>
				<input
					ref={element => {
						titleField = element
						queueMicrotask(() => element.focus())
					}}
					id='ticket-title'
					value={title()}
					placeholder={content.draft.titlePlaceholder.value}
					autocomplete='off'
					spellcheck={false}
					aria-invalid={missingTitle() ? 'true' : undefined}
					class={`${FIELD} h-9 text-[15px]`}
					onInput={(event: InputEvent & { readonly currentTarget: HTMLInputElement }) => {
						setTitle(event.currentTarget.value)
						setMissingTitle(false)
					}}
				/>
				<Show when={missingTitle()} fallback={<p class='text-faint text-[11px]'>{content.draft.titleHint.value}</p>}>
					<p role='alert' class='text-red text-[11px]'>
						{content.draft.titleMissing.value}
					</p>
				</Show>
			</div>
			<div class='flex flex-col gap-1.5'>
				<label class={LABEL} for='ticket-body'>
					{content.draft.body.value}
				</label>
				<textarea
					id='ticket-body'
					rows={8}
					value={body()}
					class={`${FIELD} resize-y py-1.5 font-mono text-xs`}
					onInput={(event: InputEvent & { readonly currentTarget: HTMLTextAreaElement }) =>
						setBody(event.currentTarget.value)
					}
				/>
				<p class='text-faint text-[11px]'>{content.draft.bodyHint.value}</p>
			</div>
			<div class='grid grid-cols-2 gap-3'>
				<div class='flex flex-col gap-1.5'>
					<label class={LABEL} for='ticket-priority'>
						{content.draft.priority.value}
					</label>
					<select
						id='ticket-priority'
						value={priority()}
						class={`${FIELD} h-8`}
						onChange={(event: Event & { readonly currentTarget: HTMLSelectElement }) =>
							setPriority(event.currentTarget.value as Priority)
						}
					>
						<For each={[...PRIORITIES].reverse()}>
							{value => <option value={value}>{records.priorities[value].value}</option>}
						</For>
					</select>
				</div>
				<div class='flex flex-col gap-1.5'>
					<label class={LABEL} for='ticket-size'>
						{content.draft.size.value}
					</label>
					<select
						id='ticket-size'
						value={size() === undefined ? '' : String(size())}
						class={`${FIELD} h-8`}
						onChange={(event: Event & { readonly currentTarget: HTMLSelectElement }) => {
							const value = Number(event.currentTarget.value)
							setSize(SIZES.find(item => item === value))
						}}
					>
						<option value=''>{content.draft.unsized.value}</option>
						<For each={SIZES}>{value => <option value={String(value)}>{String(value)}</option>}</For>
					</select>
				</div>
				<div class='flex flex-col gap-1.5'>
					<div class='flex items-center justify-between'>
						<label class={LABEL} for='ticket-assignee'>
							{content.assignee.value}
						</label>
						<Show when={user() !== '' && assignee() !== user()}>
							<button type='button' class='text-muted hover:text-fg text-[11px]' onClick={() => setAssignee(user())}>
								{content.assignToMe.value}
							</button>
						</Show>
					</div>
					<input
						id='ticket-assignee'
						value={assignee()}
						maxlength={200}
						autocomplete='off'
						spellcheck={false}
						class={`${FIELD} h-8`}
						onInput={event => setAssignee(event.currentTarget.value)}
					/>
				</div>
				<div class='flex flex-col gap-1.5'>
					<Show
						when={dueDate() !== undefined}
						fallback={
							<>
								<span class={LABEL}>{content.dueDate.value}</span>
								<button
									type='button'
									class={`${FIELD} text-muted hover:text-fg h-8 text-left`}
									onClick={() => setDueDate(localDay(clock.now()))}
								>
									{content.addDueDate.value}
								</button>
							</>
						}
					>
						<div class='flex items-center justify-between'>
							<label class={LABEL} for='ticket-due'>
								{content.dueDate.value}
							</label>
							<button type='button' class='text-muted hover:text-fg text-[11px]' onClick={() => setDueDate(undefined)}>
								{content.clearDate.value}
							</button>
						</div>
						<input
							ref={element => queueMicrotask(() => element.focus())}
							id='ticket-due'
							type='date'
							value={dueDate()}
							class={`${FIELD} h-8`}
							onInput={event => setDueDate(event.currentTarget.value)}
						/>
					</Show>
				</div>
				<div class='flex flex-col gap-1.5'>
					<label class={LABEL} for='ticket-tags'>
						{content.tags.value}
					</label>
					<input
						id='ticket-tags'
						value={tags()}
						placeholder={content.tagsPlaceholder.value}
						class={`${FIELD} h-8 font-mono`}
						onInput={event => setTags(event.currentTarget.value)}
					/>
				</div>
				<div class='flex flex-col gap-1.5'>
					<label class={LABEL} for='ticket-note'>
						{content.note.value}
					</label>
					<input
						id='ticket-note'
						value={note()}
						placeholder={content.notePlaceholder.value}
						maxlength={200}
						class={`${FIELD} h-8`}
						onInput={event => setNote(event.currentTarget.value)}
					/>
				</div>
			</div>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red text-xs'>
						{content.draft.errors[failure()].value}
					</p>
				)}
			</Show>
			<div class='flex items-center justify-end gap-2 pt-2'>
				<span class='text-faint me-auto font-mono text-[11px]'>{content.createHint.value}</span>
				<button
					type='button'
					class='text-muted hover:text-fg h-7.5 px-2 text-[13px]'
					onClick={() => props.onOpenChange(false)}
				>
					{content.draft.cancel.value}
				</button>
				<button
					type='submit'
					class='bg-fg text-canvas inline-flex h-7.5 items-center gap-1.5 px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
					disabled={pending()}
				>
					<Icon svg={Plus} />
					{content.draft.submit.value}
				</button>
			</div>
		</form>
	)
}

const NewTicketDialog = (props: NewTicketDialogProps) => {
	const content = useIntlayer('tickets')

	return (
		<Show when={props.open}>
			<div class='bg-scrim fixed inset-0 z-40' onClick={() => props.onOpenChange(false)}>
				<aside
					role='dialog'
					aria-modal='true'
					aria-label={content.newTicketTitle.value}
					class='border-line bg-canvas ms-auto flex h-full w-136 max-w-full flex-col border-l shadow-2xl'
					onClick={event => event.stopPropagation()}
				>
					<header class='border-line flex h-14 shrink-0 items-center gap-3 border-b pr-3 pl-4'>
						<div class='flex min-w-0 flex-1 flex-col'>
							<h2 class='text-fg text-[15px] font-medium'>{content.newTicketTitle.value}</h2>
							<span class='text-muted text-[11px]'>{content.newTicketIn({ project: props.projectName }).value}</span>
						</div>
						<button
							type='button'
							aria-label={content.draft.cancel.value}
							class='text-muted hover:text-fg flex size-6 items-center justify-center'
							onClick={() => props.onOpenChange(false)}
						>
							<Icon svg={X} class='size-3.5' />
						</button>
					</header>
					<Show when={props.parent}>
						{parent => (
							<div class='border-line flex items-center gap-2 border-b px-4 py-2'>
								<Icon svg={CornerDownRight} class='text-faint size-3.5' />
								<span class='text-muted text-[11px]'>{content.underParent({ title: parent().title }).value}</span>
								<button
									type='button'
									aria-label={content.removeParent.value}
									class='text-faint hover:text-fg'
									onClick={() => props.onClearParent()}
								>
									<Icon svg={X} class='size-3' />
								</button>
							</div>
						)}
					</Show>
					<NewTicketForm
						projectName={props.projectName}
						parent={props.parent}
						onClearParent={props.onClearParent}
						onOpenChange={props.onOpenChange}
						onCreate={props.onCreate}
					/>
				</aside>
			</div>
		</Show>
	)
}

export { NewTicketDialog }
