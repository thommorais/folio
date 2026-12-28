import type { Entry } from '@thom/desktop-core/domain/entry'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { Button } from '_/components/ui/button'

type WriteLogFormProps = {
	readonly project: string
	readonly tickets: readonly Ticket[]
	readonly ticket?: string
	readonly onCreated: (entry: Entry) => void
	readonly onCancel: () => void
}

const WriteLogForm = (props: WriteLogFormProps) => {
	const content = useIntlayer('activity')
	const { entries } = useContainer()
	const [chosen, setChosen] = createSignal<string>()
	const [body, setBody] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [problem, setProblem] = createSignal<'required' | 'failed'>()
	const ticket = () => chosen() ?? props.ticket ?? ''

	const submit = async () => {
		if (pending()) return
		if (ticket() === '' || body().trim() === '') {
			setProblem('required')
			return
		}
		setPending(true)
		setProblem(undefined)
		const result = await entries.create(props.project, {
			kind: 'log',
			title: '',
			body: body().trim(),
			ticket: ticket(),
		})
		setPending(false)
		if (!result.success) {
			setProblem('failed')
			return
		}
		props.onCreated(result.data)
	}

	return (
		<form
			aria-label={content.writeLog.value}
			class='border-line bg-raised mt-4 flex flex-col gap-2 rounded-lg border p-3'
			onSubmit={event => {
				event.preventDefault()
				void submit()
			}}
		>
			<select
				aria-label={content.logTicket.value}
				value={ticket()}
				class='border-field text-fg h-8 w-full border bg-transparent px-2 text-[13px]'
				onChange={event => setChosen(event.currentTarget.value)}
			>
				<option value=''>{content.chooseTicket.value}</option>
				<For each={props.tickets}>{item => <option value={item.slug}>{item.title}</option>}</For>
			</select>
			<textarea
				ref={element => queueMicrotask(() => element.focus())}
				rows={4}
				aria-label={content.logBody.value}
				value={body()}
				placeholder={content.logPlaceholder.value}
				class='border-field text-fg w-full resize-y border bg-transparent px-2 py-1.5 text-[13px]/5'
				onInput={event => setBody(event.currentTarget.value)}
			/>
			<div class='flex items-center justify-end gap-2'>
				<Show when={problem()}>
					{kind => (
						<p role='alert' class='text-red mr-auto text-xs'>
							{kind() === 'required' ? content.logRequired.value : content.logFailed.value}
						</p>
					)}
				</Show>
				<Button tone='ghost' type='button' disabled={pending()} onClick={() => props.onCancel()}>
					{content.cancel.value}
				</Button>
				<Button tone='primary' type='submit' disabled={pending()}>
					{pending() ? content.savingLog.value : content.saveLog.value}
				</Button>
			</div>
		</form>
	)
}

export { WriteLogForm }
