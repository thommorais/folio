import { durationOf, type SessionDetail, type TimelineRow, timelineOf } from '@thom/desktop-core/domain/session'
import { createMemo, createSignal, For, Show, untrack } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { ticketPath } from '_/app/route-paths'
import { useProjectData } from '_/features/project/use-project'

const PAGE = 200
const PREVIEW = 2000

const BUTTON =
	'border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 shrink-0 items-center rounded-[5px] border px-2 text-[12px] disabled:opacity-50'

const Row = (props: { readonly row: TimelineRow }) => {
	const content = useIntlayer('sessions')
	const shown = () => (props.row.text.length > PREVIEW ? `${props.row.text.slice(0, PREVIEW)}…` : props.row.text)

	return (
		<li class='border-line flex flex-col gap-1 border-b py-2'>
			<span class='text-muted flex items-center gap-2 font-mono text-[11px]'>
				<span>{content.rows[props.row.type].value}</span>
				<span class='text-fg'>{props.row.label}</span>
				<Show when={props.row.failed}>
					<span class='text-red'>{content.failed.value}</span>
				</Show>
				<time class='text-faint ms-auto' datetime={props.row.at.toISOString()}>
					{props.row.at.toLocaleTimeString()}
				</time>
			</span>
			<Show
				when={props.row.type === 'message'}
				fallback={
					<pre
						class={`font-mono text-[12px] whitespace-pre-wrap select-text ${props.row.type === 'file' ? 'bg-dim self-start px-1.5 py-0.5' : 'text-muted max-h-40 overflow-auto'}`}
					>
						{shown()}
					</pre>
				}
			>
				<pre class='text-fg font-sans text-[13px]/[1.6] whitespace-pre-wrap select-text'>{shown()}</pre>
			</Show>
		</li>
	)
}

const SessionView = (props: {
	readonly project: string
	readonly detail: SessionDetail
	readonly now: Date
	readonly onChanged: () => void
}) => {
	const content = useIntlayer('sessions')
	const { sessions } = useContainer()
	const { data } = useProjectData(() => props.project, ['tickets'])
	const [ticket, setTicket] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [failed, setFailed] = createSignal(false)
	const [summarized, setSummarized] = createSignal(false)
	const [copied, setCopied] = createSignal(false)
	const [limit, setLimit] = createSignal(PAGE)
	const [opened, setOpened] = createSignal<ReadonlySet<number>>(new Set())
	const toggle = (seq: number, open: boolean) => {
		if (untrack(opened).has(seq) === open) return
		setOpened(current => {
			const next = new Set(current)
			if (open) next.add(seq)
			else next.delete(seq)
			return next
		})
	}
	const session = () => props.detail.session
	const groups = createMemo(() => timelineOf(props.detail.events))
	const visible = createMemo(() => {
		let left = limit()
		return groups().flatMap(group => {
			const rows = group.rows.slice(0, Math.max(0, left))
			left -= rows.length
			return rows.length > 0 ? [{ sidechain: group.sidechain, rows }] : []
		})
	})
	const hidden = () => groups().reduce((total, group) => total + group.rows.length, 0) - limit()

	const attach = async () => {
		setPending(true)
		setFailed(false)
		const result = await sessions.attach(props.project, session().sourceId, ticket())
		setPending(false)
		if (!result.success) return setFailed(true)
		props.onChanged()
	}
	const summarize = async () => {
		setPending(true)
		setFailed(false)
		const result = await sessions.summarize(props.project, session().sourceId)
		setPending(false)
		if (!result.success) return setFailed(true)
		setSummarized(true)
	}
	const copy = async () => {
		await navigator.clipboard.writeText(session().sourceId)
		setCopied(true)
		setTimeout(() => setCopied(false), 1500)
	}

	return (
		<section class='min-w-0 flex-1 overflow-y-auto'>
			<div class='mx-auto flex w-full max-w-180 flex-col gap-4 px-8 py-6'>
				<div class='flex flex-col gap-2'>
					<div class='flex items-start gap-3'>
						<h2 class='text-strong min-w-0 flex-1 text-[20px]/7 font-semibold text-balance select-text'>
							{session().title}
						</h2>
						<button type='button' class={BUTTON} onClick={() => void copy()}>
							{copied() ? content.copied.value : content.copyId.value}
						</button>
					</div>
					<div class='text-muted flex flex-wrap items-center gap-2 font-mono text-[11px]'>
						<span>{session().agent}</span>
						<span>· {content.capture[session().capture].value}</span>
						<Show when={session().model}>
							<span>· {session().model}</span>
						</Show>
						<Show when={session().branch}>
							<span>· {session().branch}</span>
						</Show>
						<span>· {durationOf(session().startedAt, session().endedAt, props.now)}</span>
						<Show when={session().ticket}>
							{slug => (
								<a class='text-fg hover:underline' href={ticketPath(props.project, slug())}>
									· {slug()}
								</a>
							)}
						</Show>
					</div>
				</div>

				<div class='flex flex-wrap items-center gap-2'>
					<select
						aria-label={content.ticket.value}
						class='border-field bg-raised text-fg h-7 max-w-64 border px-1 text-[12px]'
						onChange={event => setTicket(event.currentTarget.value)}
					>
						<option value=''>{content.noTicket.value}</option>
						<For each={data()?.tickets ?? []}>
							{item => (
								<option value={item.slug} selected={item.slug === ticket()}>
									{item.title}
								</option>
							)}
						</For>
					</select>
					<button type='button' class={BUTTON} disabled={pending() || ticket() === ''} onClick={() => void attach()}>
						{content.attach.value}
					</button>
					<button
						type='button'
						class={BUTTON}
						disabled={pending() || session().ticket === undefined}
						onClick={() => void summarize()}
					>
						{content.summarize.value}
					</button>
					<Show when={summarized()}>
						<span class='text-muted text-[12px]'>{content.summarized.value}</span>
					</Show>
					<Show when={failed()}>
						<span role='alert' class='text-red text-[12px]'>
							{content.actionFailed.value}
						</span>
					</Show>
				</div>

				<Show when={groups().length > 0} fallback={<p class='text-muted text-[13px]'>{content.noEvents.value}</p>}>
					<ol class='flex flex-col'>
						<For each={visible()}>
							{group => (
								<Show when={group.sidechain} fallback={<For each={group.rows}>{row => <Row row={row} />}</For>}>
									<li class='border-line border-b py-2'>
										<details
											open={opened().has(group.rows[0]?.seq ?? 0)}
											onToggle={event => toggle(group.rows[0]?.seq ?? 0, event.currentTarget.open)}
										>
											<summary class='text-muted cursor-pointer font-mono text-[11px]'>
												{content.sidechain({ count: String(group.rows.length) }).value}
											</summary>
											<ol class='border-line mt-1 border-l pl-3'>
												<For each={group.rows}>{row => <Row row={row} />}</For>
											</ol>
										</details>
									</li>
								</Show>
							)}
						</For>
					</ol>
				</Show>
				<Show when={hidden() > 0}>
					<button type='button' class={BUTTON} onClick={() => setLimit(value => value + PAGE)}>
						{content.showMore({ count: String(Math.min(PAGE, hidden())) }).value}
					</button>
				</Show>
			</div>
		</section>
	)
}

export { SessionView }
