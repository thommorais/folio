import { formatAge } from '@thom/desktop-core/domain/age'
import { excerptOf } from '@thom/desktop-core/domain/excerpt'
import { hasBugWriteup, type Knowledge } from '@thom/desktop-core/domain/knowledge'
import { useNavigate, useParams } from '@solidjs/router'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { knowledgePath } from '_/app/route-paths'
import { BookOpenThin as BookOpen, Copy, Plus, MagnifyingGlass as Search } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { Markdown } from '_/components/markdown/markdown'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { SelectHint } from '_/components/states/select-hint'
import { Gone } from '_/components/states/gone'
import { knowledgeMachine } from './knowledge.machine'

const Field = (props: { readonly label: string; readonly children: string; readonly mono?: boolean }) => (
	<div class='border-line grid grid-cols-[7rem_minmax(0,1fr)] items-start gap-3 border-b px-3 py-2.5'>
		<span class='text-muted text-[12px]'>{props.label}</span>
		<Show when={props.children.trim() !== ''} fallback={<span class='text-faint font-mono text-[12px]'>—</span>}>
			<span class={`text-fg text-[13px] select-text ${props.mono ? 'font-mono text-[12px]' : ''}`}>
				{props.children}
			</span>
		</Show>
	</div>
)

const KnowledgeDetail = (props: { readonly note: Knowledge; readonly now: Date; readonly onUpdated: () => void }) => {
	const content = useIntlayer('knowledge')
	const { knowledge } = useContainer()
	const [editing, setEditing] = createSignal(false)
	const [title, setTitle] = createSignal('')
	const [body, setBody] = createSignal('')
	const [tags, setTags] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [failed, setFailed] = createSignal(false)
	const start = () => {
		setTitle(props.note.title)
		setBody(props.note.body)
		setTags(props.note.tags.join(', '))
		setFailed(false)
		setEditing(true)
	}
	const save = async () => {
		setPending(true)
		setFailed(false)
		const result = await knowledge.update(props.note.slug, {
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
		setEditing(false)
		props.onUpdated()
	}

	return (
		<section class='min-w-0 flex-1 overflow-y-auto'>
			<div class='mx-auto flex w-full max-w-180 flex-col gap-5 px-8 py-6'>
				<div class='flex flex-col gap-2'>
					<div class='flex items-start gap-3'>
						<h2 class='text-strong min-w-0 flex-1 text-[22px]/7 font-medium'>{props.note.title}</h2>
						<button
							type='button'
							class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 shrink-0 items-center rounded-[5px] border px-2 text-[12px]'
							onClick={() => start()}
						>
							{content.edit.value}
						</button>
					</div>
					<div class='text-muted flex flex-wrap items-center gap-2 font-mono text-[11px]'>
						<For each={props.note.tags}>{tag => <span class='border-edge border px-1 py-0.5'>{tag}</span>}</For>
						<span>{hasBugWriteup(props.note) ? content.bugWriteup.value : content.snippet.value}</span>
						<span>·</span>
						<time datetime={props.note.updatedAt.toISOString()}>
							{content.updated({ age: formatAge(props.note.updatedAt, props.now) }).value}
						</time>
					</div>
				</div>

				<Show when={hasBugWriteup(props.note)}>
					<section class='border-line border' aria-label={content.bugWriteup.value}>
						<Field label={content.symptom.value} children={props.note.symptom} />
						<div class='border-line grid grid-cols-[7rem_minmax(0,1fr)] items-start gap-3 border-b px-3 py-2.5'>
							<span class='text-muted text-[12px]'>{content.errors.value}</span>
							<div class='flex min-w-0 flex-col gap-1'>
								<Show
									when={props.note.errors.length > 0}
									fallback={<span class='text-faint font-mono text-[12px]'>—</span>}
								>
									<For each={props.note.errors}>
										{error => (
											<code class='bg-dim flex items-start gap-1.5 px-1.5 py-1 font-mono text-[12px] whitespace-pre-wrap'>
												<span class='min-w-0 flex-1 select-text'>{error}</span>
												<span aria-hidden='true' class='text-faint'>
													<Icon svg={Copy} class='size-3' />
												</span>
											</code>
										)}
									</For>
								</Show>
							</div>
						</div>
						<Field label={content.cause.value} children={props.note.cause} />
						<Field label={content.fix.value} children={props.note.fix} />
						<Field label={content.verification.value} children={props.note.verification} />
						<Field label={content.source.value} children={props.note.source} />
					</section>
				</Show>

				<Show when={editing()}>
					<div class='border-line flex flex-col gap-2 border p-3'>
						<input
							aria-label={content.draftTitle.value}
							value={title()}
							class='border-field text-fg h-8 border bg-transparent px-2 text-[14px]'
							onInput={event => setTitle(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.draftBody.value}
							rows={10}
							value={body()}
							class='border-field text-fg w-full resize-y border bg-transparent p-2 font-mono text-xs'
							onInput={event => setBody(event.currentTarget.value)}
						/>
						<input
							aria-label={content.tagsLabel.value}
							value={tags()}
							class='border-field text-fg h-8 border bg-transparent px-2 font-mono text-xs'
							onInput={event => setTags(event.currentTarget.value)}
						/>
						<Show when={failed()}>
							<p role='alert' class='text-red text-[11px]'>
								{content.editFailed.value}
							</p>
						</Show>
						<div class='flex gap-2'>
							<button
								type='button'
								disabled={pending()}
								class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
								onClick={() => void save()}
							>
								{pending() ? content.saving.value : content.save.value}
							</button>
							<button type='button' class='text-muted h-7 px-2 text-[12px]' onClick={() => setEditing(false)}>
								{content.cancel.value}
							</button>
						</div>
					</div>
				</Show>

				<section aria-label={content.body.value}>
					<Show when={props.note.body.trim() !== ''} fallback={<p class='text-muted text-[13px]'>No body.</p>}>
						<Markdown source={props.note.body} class='text-[15px]/[1.65]' />
					</Show>
				</section>
			</div>
		</section>
	)
}

const KnowledgePage = () => {
	const content = useIntlayer('knowledge')
	const params = useParams<{ readonly note?: string }>()
	const navigate = useNavigate()
	const container = useContainer()
	const [query, setQuery] = createSignal('')
	const [creating, setCreating] = createSignal(false)
	const [title, setTitle] = createSignal('')
	const [body, setBody] = createSignal('')
	const [tags, setTags] = createSignal('')
	const [pending, setPending] = createSignal(false)
	const [createError, setCreateError] = createSignal<'invalid' | 'not-found' | 'unavailable'>()
	const [snapshot, send] = useActor(
		knowledgeMachine.provide({
			actors: {
				load: fromPromise(() => container.knowledge.list()),
			},
		}),
	)
	const notes = () => snapshot().context.notes ?? []
	const loading = () => snapshot().matches('loading')
	const filtered = createMemo(() => {
		const needle = query().trim().toLowerCase()
		if (needle === '') return notes()
		return notes().filter(note => `${note.title} ${note.body} ${note.tags.join(' ')}`.toLowerCase().includes(needle))
	})
	const selected = () =>
		params.note ? notes().find(note => note.slug === params.note || note.id === params.note) : undefined
	const create = async () => {
		if (title().trim() === '') {
			setCreateError('invalid')
			return
		}
		setPending(true)
		setCreateError(undefined)
		const result = await container.knowledge.create({
			title: title(),
			body: body(),
			tags: tags()
				.split(',')
				.map(tag => tag.trim())
				.filter(tag => tag !== ''),
		})
		setPending(false)
		if (!result.success) {
			setCreateError(result.error)
			return
		}
		setCreating(false)
		setTitle('')
		setBody('')
		setTags('')
		send({ type: 'RETRY' })
		navigate(knowledgePath(result.data.slug))
	}
	useDataRefresh(() => send({ type: 'RETRY' }))

	return (
		<div class='flex h-full'>
			<section class='bg-panel border-line flex h-full w-105 shrink-0 flex-col border-r'>
				<header
					data-tauri-drag-region
					class='border-line flex h-12 shrink-0 items-center justify-between gap-2 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
				>
					<div class='flex min-w-0 flex-col'>
						<h1 class='text-strong text-[15px] font-semibold'>{content.title.value}</h1>
						<span class='text-muted text-[11px]'>{content.hint.value}</span>
					</div>
					<button
						type='button'
						class='folio-primary inline-flex h-6 items-center gap-1 px-2 text-[12px] hover:opacity-90'
						onClick={() => setCreating(value => !value)}
					>
						<Icon svg={Plus} class='size-3' />
						{content.newNote.value}
					</button>
				</header>
				<Show when={creating()}>
					<div class='border-line motion-safe:animate-folio-open flex flex-col gap-2 border-b p-3'>
						<input
							aria-label={content.draftTitle.value}
							placeholder={content.draftTitle.value}
							value={title()}
							class='border-field text-fg h-7 border bg-transparent px-2 text-[13px]'
							onInput={event => setTitle(event.currentTarget.value)}
						/>
						<textarea
							aria-label={content.draftBody.value}
							placeholder={content.draftBody.value}
							value={body()}
							class='border-field text-fg min-h-20 border bg-transparent p-2 text-[13px]'
							onInput={event => setBody(event.currentTarget.value)}
						/>
						<input
							aria-label={content.tagsLabel.value}
							placeholder={content.tagsLabel.value}
							value={tags()}
							class='border-field text-fg h-7 border bg-transparent px-2 font-mono text-[12px]'
							onInput={event => setTags(event.currentTarget.value)}
						/>
						<Show when={createError()}>
							{failure => (
								<p role='alert' class='text-red text-[11px]'>
									{content.createErrors[failure()].value}
								</p>
							)}
						</Show>
						<div class='flex gap-2'>
							<button
								type='button'
								class='folio-primary inline-flex h-7 items-center px-2 text-[12px] hover:opacity-90 disabled:opacity-50'
								disabled={pending()}
								onClick={() => void create()}
							>
								{pending() ? content.creating.value : content.create.value}
							</button>
							<button type='button' class='text-muted h-7 px-2 text-[12px]' onClick={() => setCreating(false)}>
								{content.cancel.value}
							</button>
						</div>
					</div>
				</Show>
				<div class='border-line flex shrink-0 items-center gap-1.5 border-b px-3 py-2'>
					<label class='border-line text-muted focus-within:outline-blue flex h-7.5 w-full items-center gap-1.5 border px-2 focus-within:outline-2 focus-within:-outline-offset-1'>
						<Icon svg={Search} class='size-3.5' />
						<input
							type='search'
							aria-label={content.search.value}
							placeholder={content.search.value}
							class='text-fg placeholder:text-faint focus-bare w-full bg-transparent text-[13px]'
							onInput={event => setQuery(event.currentTarget.value)}
						/>
					</label>
				</div>
				<div class='min-h-0 flex-1 overflow-y-auto'>
					<Show when={snapshot().matches('failed')}>
						<LoadError class='m-3' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
					</Show>
					<Show when={!loading()} fallback={<RowSkeleton class='p-3' />}>
						<ul>
							<For
								each={filtered()}
								fallback={
									notes().length > 0 ? (
										<li class='text-muted px-3 py-3 text-[13px]'>{content.noMatch.value}</li>
									) : (
										<li class='flex flex-col items-center gap-2 px-6 py-10 text-center'>
											<span class='border-line flex size-8 items-center justify-center border'>
												<Icon svg={BookOpen} class='text-muted size-4' />
											</span>
											<span class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</span>
											<p class='text-muted max-w-64 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
											<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>
												{content.emptyHint.value}
											</code>
										</li>
									)
								}
							>
								{note => (
									<li class={`border-line border-b ${selected()?.id === note.id ? 'bg-dim' : ''}`}>
										<a href={knowledgePath(note.slug)} class='flex flex-col gap-1 px-3 py-2.5'>
											<span class='flex items-baseline gap-2'>
												<span class='text-fg min-w-0 flex-1 truncate text-[13px] font-medium'>{note.title}</span>
												<span class='text-faint font-mono text-[11px]'>
													{content.updated({ age: formatAge(note.updatedAt, new Date()) }).value}
												</span>
											</span>
											<span class='text-muted line-clamp-2 text-xs text-pretty'>
												{excerptOf(note.title, note.body)}
											</span>
											<Show when={note.tags.length > 0}>
												<span class='flex gap-1'>
													<For each={note.tags}>
														{tag => <span class='border-line text-faint border px-1 font-mono text-[10px]'>{tag}</span>}
													</For>
												</span>
											</Show>
										</a>
									</li>
								)}
							</For>
						</ul>
					</Show>
				</div>
			</section>
			<Show when={!snapshot().matches('failed')}>
				<Show when={!loading()} fallback={<RowSkeleton class='m-6 flex-1' rows={6} />}>
					<Show
						when={selected()}
						fallback={
							<Show
								when={params.note}
								fallback={
									notes().length > 0 ? (
										<SelectHint text={content.selectOne.value} />
									) : (
										<div class='flex min-w-0 flex-1 flex-col items-center justify-center gap-2 px-8 text-center'>
											<Icon svg={BookOpen} class='text-muted mb-1 size-5' />
											<p class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</p>
											<p class='text-muted max-w-72 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
											<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>
												{content.emptyHint.value}
											</code>
										</div>
									)
								}
							>
								<Gone
									title={content.goneTitle.value}
									detail={content.goneDetail.value}
									backLabel={content.backToNotes.value}
									backHref={knowledgePath()}
								/>
							</Show>
						}
					>
						{note => <KnowledgeDetail note={note()} now={new Date()} onUpdated={() => send({ type: 'RETRY' })} />}
					</Show>
				</Show>
			</Show>
		</div>
	)
}

export { KnowledgePage }
