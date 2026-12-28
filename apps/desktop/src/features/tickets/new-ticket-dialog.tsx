import { PRIORITIES, type Priority, SIZES, type Size, type Ticket } from '@thom/desktop-core/domain/ticket'
import { localDay } from '@thom/desktop-core/domain/day'
import type { TicketDraft, TicketsError } from '@thom/desktop-core/ports/tickets'
import { createEffect, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { useUserName } from '_/app/use-user-name'
import { ArrowBendDownRight as CornerDownRight, Plus, X } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Modal } from '_/components/ui/modal'

type NewTicketDialogProps = {
	readonly open: boolean
	readonly onOpenChange: (open: boolean) => void
	readonly projectName: string
	readonly parent?: Ticket
	readonly onClearParent: () => void
	readonly onCreate: (draft: TicketDraft) => Promise<TicketsError | undefined>
}

type NewTicketFormProps = Omit<NewTicketDialogProps, 'open' | 'onOpenChange'> & {
	readonly onCancel: () => void
	readonly onDirty: (dirty: boolean) => void
	readonly onField: (field: EventTarget) => void
}

const FIELD = 'border-field text-fg w-full border bg-transparent px-2 text-[13px]'
const LABEL = 'text-muted text-xs'

const NewTicketForm = (props: NewTicketFormProps) => {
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

	createEffect(
		() => dueDate() !== undefined || [title(), body(), tags(), note(), assignee()].some(value => value.trim() !== ''),
		dirty => {
			props.onDirty(dirty)
		},
	)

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
			onFocusIn={event => props.onField(event.target)}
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
					}}
					id='ticket-title'
					autofocus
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
				<button type='button' class='text-muted hover:text-fg h-7.5 px-2 text-[13px]' onClick={() => props.onCancel()}>
					{content.draft.cancel.value}
				</button>
				<button
					type='submit'
					class='folio-primary inline-flex h-7.5 items-center gap-1.5 px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
					disabled={pending()}
				>
					<Icon svg={Plus} />
					{content.draft.submit.value}
				</button>
			</div>
		</form>
	)
}

const NewTicketPanel = (props: Omit<NewTicketDialogProps, 'open'>) => {
	const content = useIntlayer('tickets')
	const [dirty, setDirty] = createSignal(false)
	const [asking, setAsking] = createSignal(false)
	let field: EventTarget | undefined

	const requestClose = () => {
		if (!dirty()) return props.onOpenChange(false)
		if (asking()) return
		setAsking(true)
	}
	const keepEditing = () => {
		setAsking(false)
		if (field instanceof HTMLElement) field.focus()
	}

	return (
		<Modal
			label={content.newTicketTitle.value}
			onClose={requestClose}
			scrimClass='motion-safe:animate-bloom-solid-reveal'
			class='motion-safe:animate-folio-panel ms-auto h-full w-136 max-w-full border-l'
		>
			<header class='border-line flex h-14 shrink-0 items-center gap-3 border-b pr-3 pl-4'>
				<div class='flex min-w-0 flex-1 flex-col'>
					<h2 class='text-strong text-[15px] font-semibold'>{content.newTicketTitle.value}</h2>
					<span class='text-muted text-[11px]'>{content.newTicketIn({ project: props.projectName }).value}</span>
				</div>
				<button
					type='button'
					aria-label={content.draft.cancel.value}
					class='text-muted hover:text-fg flex size-6 items-center justify-center'
					onClick={requestClose}
				>
					<Icon svg={X} class='size-3.5' />
				</button>
			</header>
			<Show when={asking()}>
				<div
					role='alertdialog'
					aria-label={content.draft.discardTitle.value}
					class='border-line bg-dim motion-safe:animate-folio-open flex shrink-0 items-center gap-2 border-b py-2 pr-3 pl-4'
				>
					<p class='text-fg min-w-0 flex-1 text-[13px]'>{content.draft.discardTitle.value}</p>
					<button
						type='button'
						class='border-line text-red hover:bg-dim h-7 shrink-0 border px-2 text-[12px]'
						onClick={() => props.onOpenChange(false)}
					>
						{content.draft.discard.value}
					</button>
					<button
						ref={element => queueMicrotask(() => element.focus())}
						type='button'
						class='folio-primary h-7 shrink-0 px-2 text-[12px] hover:opacity-90'
						onClick={keepEditing}
					>
						{content.draft.keepEditing.value}
					</button>
				</div>
			</Show>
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
				onCancel={requestClose}
				onDirty={setDirty}
				onField={target => {
					field = target
				}}
				onCreate={props.onCreate}
			/>
		</Modal>
	)
}

const NewTicketDialog = (props: NewTicketDialogProps) => (
	<Show when={props.open}>
		<NewTicketPanel
			projectName={props.projectName}
			parent={props.parent}
			onOpenChange={props.onOpenChange}
			onClearParent={props.onClearParent}
			onCreate={props.onCreate}
		/>
	</Show>
)

export { NewTicketDialog }
