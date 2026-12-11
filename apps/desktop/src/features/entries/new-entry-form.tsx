import type { Entry } from '@thom/desktop-core/domain/entry'
import { useContainer } from '_/app/container'
import { createSignal, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'

type NewEntryFormProps = {
	readonly project: string
	readonly kind: 'doc' | 'journal'
	readonly heading: string
	readonly onCreated: (entry: Entry) => void
	readonly onCancel: () => void
}

const NewEntryForm = (props: NewEntryFormProps) => {
	const content = useIntlayer('new-entry')
	const { entries } = useContainer()
	const [title, setTitle] = createSignal('')
	const [body, setBody] = createSignal('')
	const [tags, setTags] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [missingTitle, setMissingTitle] = createSignal(false)
	const [failed, setFailed] = createSignal(false)

	const submit = async () => {
		if (title().trim() === '') {
			setMissingTitle(true)
			return
		}
		setPending(true)
		setFailed(false)
		const result = await entries.create(props.project, {
			kind: props.kind,
			title: title().trim(),
			body: body(),
			tags: tags()
				.split(',')
				.map(tag => tag.trim())
				.filter(tag => tag !== ''),
		})
		setPending(false)
		if (!result.success) {
			setFailed(true)
			return
		}
		props.onCreated(result.data)
	}

	return (
		<form
			class='border-line bg-dim/20 mt-4 flex flex-col gap-2 border p-3'
			onSubmit={event => {
				event.preventDefault()
				void submit()
			}}
		>
			<h2 class='text-fg text-[13px] font-medium'>{props.heading}</h2>
			<div class='flex flex-col gap-1'>
				<label class='text-muted text-xs' for='new-entry-title'>
					{content.title.value}
				</label>
				<input
					id='new-entry-title'
					value={title()}
					placeholder={content.titlePlaceholder.value}
					aria-invalid={missingTitle() ? 'true' : undefined}
					class='border-line text-fg focus:border-fg h-8 w-full border bg-transparent px-2 text-[13px] outline-none'
					onInput={event => {
						setTitle(event.currentTarget.value)
						setMissingTitle(false)
					}}
				/>
				<Show when={missingTitle()}>
					<p class='text-red text-[11px]'>{content.titleRequired.value}</p>
				</Show>
			</div>
			<div class='flex flex-col gap-1'>
				<label class='text-muted text-xs' for='new-entry-body'>
					{content.body.value}
				</label>
				<textarea
					id='new-entry-body'
					rows={5}
					value={body()}
					placeholder={content.bodyPlaceholder.value}
					class='border-line text-fg focus:border-fg w-full resize-y border bg-transparent px-2 py-1.5 font-mono text-xs outline-none'
					onInput={event => setBody(event.currentTarget.value)}
				/>
			</div>
			<div class='flex items-end gap-2'>
				<div class='flex flex-1 flex-col gap-1'>
					<label class='text-muted text-xs' for='new-entry-tags'>
						{content.tags.value}
					</label>
					<input
						id='new-entry-tags'
						value={tags()}
						placeholder={content.tagsPlaceholder.value}
						class='border-line text-fg focus:border-fg h-8 w-full border bg-transparent px-2 font-mono text-xs outline-none'
						onInput={event => setTags(event.currentTarget.value)}
					/>
				</div>
				<button type='button' class='text-muted hover:text-fg h-8 px-2 text-[13px]' onClick={() => props.onCancel()}>
					{content.cancel.value}
				</button>
				<button
					type='submit'
					disabled={pending()}
					class='bg-fg text-canvas inline-flex h-8 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
				>
					{content.submit.value}
				</button>
			</div>
			<Show when={failed()}>
				<p role='alert' class='text-red text-xs'>
					{content.failed.value}
				</p>
			</Show>
		</form>
	)
}

export { NewEntryForm }
