import { Dialog } from '@journ/bloom-solid/dialog'
import { PRIORITIES, type Priority, SIZES, type Size } from '@thom/desktop-core/domain/ticket'
import type { TicketDraft, TicketsError } from '@thom/desktop-core/ports/tickets'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { Button } from '_/components/ui/button'

type NewTicketDialogProps = {
	readonly open: boolean
	readonly onOpenChange: (open: boolean) => void
	readonly onCreate: (draft: TicketDraft) => Promise<TicketsError | undefined>
}

const FIELD = 'border-line text-fg focus:border-fg w-full border bg-transparent px-2 text-[13px] outline-none'
const LABEL = 'text-muted text-xs'

const NewTicketForm = (props: Omit<NewTicketDialogProps, 'open'>) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')
	const [title, setTitle] = createSignal('')
	const [body, setBody] = createSignal('')
	const [priority, setPriority] = createSignal<Priority>('medium')
	const [size, setSize] = createSignal<Size>()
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
			...(size() ? { size: size() } : {}),
		})
		setPending(false)
		if (failure) setError(failure)
	}

	return (
		<form
			novalidate
			class='flex flex-col gap-4'
			onSubmit={event => {
				event.preventDefault()
				void submit()
			}}
		>
			<Dialog.Title class='text-fg text-base font-medium'>{content.newTicketTitle.value}</Dialog.Title>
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
					aria-describedby={missingTitle() ? 'ticket-title-error' : 'ticket-title-hint'}
					class={`${FIELD} h-8`}
					onInput={(event: InputEvent & { readonly currentTarget: HTMLInputElement }) => {
						setTitle(event.currentTarget.value)
						setMissingTitle(false)
					}}
				/>
				<Show
					when={missingTitle()}
					fallback={
						<p id='ticket-title-hint' class='text-faint text-[11px]'>
							{content.draft.titleHint.value}
						</p>
					}
				>
					<p id='ticket-title-error' class='text-red text-[11px]'>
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
					rows={7}
					value={body()}
					class={`${FIELD} resize-none py-1.5 font-mono text-xs`}
					onInput={(event: InputEvent & { readonly currentTarget: HTMLTextAreaElement }) => setBody(event.currentTarget.value)}
				/>
				<p class='text-faint text-[11px]'>{content.draft.bodyHint.value}</p>
			</div>
			<div class='flex gap-3'>
				<div class='flex flex-1 flex-col gap-1.5'>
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
				<div class='flex flex-1 flex-col gap-1.5'>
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
			</div>
			<Show when={error()}>
				{failure => (
					<p role='alert' class='text-red text-xs'>
						{content.draft.errors[failure()].value}
					</p>
				)}
			</Show>
			<div class='flex items-center justify-end gap-2'>
				<Button tone='ghost' type='button' disabled={pending()} onClick={() => props.onOpenChange(false)}>
					{content.draft.cancel.value}
				</Button>
				<Button tone='primary' type='submit' pending={pending()}>
					{content.draft.submit.value}
				</Button>
			</div>
		</form>
	)
}

const NewTicketDialog = (props: NewTicketDialogProps) => (
	<Dialog.Root open={props.open} onOpenChange={props.onOpenChange}>
		<Dialog.Content class='bg-canvas border-line rounded-none border'>
			<Show when={props.open}>
				<NewTicketForm onOpenChange={props.onOpenChange} onCreate={props.onCreate} />
			</Show>
		</Dialog.Content>
	</Dialog.Root>
)

export { NewTicketDialog }
