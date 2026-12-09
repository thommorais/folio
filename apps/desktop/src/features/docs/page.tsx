import { formatAge } from '@thom/desktop-core/domain/age'
import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { useParams } from '@solidjs/router'
import { ChevronRight, Search } from 'lucide-static'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { docPath, ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Gone } from '_/components/states/gone'
import { EntryReader } from '_/features/entries/reader'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { useProjectData } from '_/features/project/use-project'
import { useContainer } from '_/app/container'

const DocRow = (props: { readonly project: string; readonly doc: Entry; readonly now: Date }) => {
	const content = useIntlayer('docs')
	const title = () => props.doc.title || entryHeadline(props.doc)

	return (
		<li class='border-line border-b py-3'>
			<a href={docPath(props.project, props.doc.slug)} class='text-fg block text-[13px] font-medium hover:underline'>
				{title()}
			</a>
			<p class='text-muted line-clamp-2 text-xs text-pretty'>{entryHeadline(props.doc)}</p>
			<div class='text-faint flex flex-wrap items-center gap-2 pt-1 font-mono text-[11px]'>
				<Show when={props.doc.slug}>{slug => <span class='border-line border px-1 py-0.5'>{slug()}</span>}</Show>
				<span>{content.updated({ age: formatAge(props.doc.updatedAt, props.now) }).value}</span>
				<Show when={props.doc.createdBy}>
					{author => (
						<>
							<span>·</span>
							<span>{author()}</span>
						</>
					)}
				</Show>
				<For each={props.doc.tags}>{tag => <span class='border-line border px-1 py-0.5'>{tag}</span>}</For>
			</div>
		</li>
	)
}

const DocDetail = (props: {
	readonly project: string
	readonly reference: string
	readonly docs: readonly Entry[]
	readonly loading: boolean
	readonly failed: boolean
	readonly onRetry: () => void
}) => {
	const content = useIntlayer('docs')
	const { entries } = useContainer()
	const [editing, setEditing] = createSignal(false)
	const [draft, setDraft] = createSignal('')
	const [override, setOverride] = createSignal<Entry>()
	const [saving, setSaving] = createSignal(false)
	const [saveError, setSaveError] = createSignal(false)
	const [slashOpen, setSlashOpen] = createSignal(false)
	let editor: HTMLTextAreaElement | undefined
	const wrap = (before: string, after = '') => {
		if (editor === undefined) return
		const start = editor.selectionStart
		const end = editor.selectionEnd
		const value = draft()
		const next = `${value.slice(0, start)}${before}${value.slice(start, end)}${after}${value.slice(end)}`
		setDraft(next)
		queueMicrotask(() => {
			editor?.focus()
			editor?.setSelectionRange(start + before.length, end + before.length)
		})
	}
	const prefix = (marker: string) => {
		if (editor === undefined) return
		const start = editor.selectionStart
		const value = draft()
		const lineStart = value.lastIndexOf('\n', start - 1) + 1
		const next = `${value.slice(0, lineStart)}${marker}${value.slice(lineStart)}`
		setDraft(next)
		queueMicrotask(() => {
			editor?.focus()
			editor?.setSelectionRange(start + marker.length, start + marker.length)
		})
	}
	const insertBlock = (snippet: string) => {
		const value = draft()
		const next = value.endsWith('/') ? `${value.slice(0, -1)}${snippet}` : `${value}${snippet}`
		setDraft(next)
		setSlashOpen(false)
		queueMicrotask(() => editor?.focus())
	}
	const doc = () => props.docs.find(entry => entry.slug === props.reference || entry.id === props.reference)
	const current = () => override() ?? doc()
	const startEdit = () => {
		const entry = current()
		if (!entry) return
		setDraft(entry.body)
		setSaveError(false)
		setEditing(true)
	}
	const save = async () => {
		const entry = current()
		if (!entry) return
		setSaving(true)
		const result = await entries.save(props.project, entry.id, draft())
		setSaving(false)
		if (!result.success) {
			setSaveError(true)
			return
		}
		setOverride(result.data)
		setEditing(false)
	}

	return (
		<Show when={!props.loading} fallback={<RowSkeleton class='p-6' rows={6} />}>
			<Show when={!props.failed}>
				<Show
					when={current()}
					fallback={
						<Gone
							title={content.goneTitle.value}
							detail={content.goneDetail.value}
							backLabel={content.backToDocs.value}
							backHref={docPath(props.project)}
						/>
					}
				>
					{entry => (
						<Show
							when={editing()}
							fallback={
								<EntryReader
									entry={entry()}
									kindLabel={content.kind.value}
									backHref={docPath(props.project)}
									backLabel={content.backToDocs.value}
									cli={`folio doc get ${entry().slug ?? entry().id} --project ${props.project}`}
									onThisPage={content.onThisPage.value}
									updated={age => content.updated({ age }).value}
									underTicket={id => content.underTicket({ id }).value}
									now={new Date()}
									actions={
										<button
											type='button'
											class='border-line text-fg hover:bg-dim inline-flex h-7 items-center border px-2 text-[13px]'
											onClick={startEdit}
										>
											{content.edit.value}
										</button>
									}
								/>
							}
						>
							<div class='h-full overflow-y-auto'>
								<div class='border-line flex h-11 items-center gap-2 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
									<a href={docPath(props.project)} class='text-muted hover:text-fg text-[13px]'>
										{content.backToDocs.value}
									</a>
									<Icon svg={ChevronRight} class='text-faint size-3' />
									<span class='text-fg truncate text-[13px]'>{entry().title || entryHeadline(entry())}</span>
									<span class='flex-1' />
									<button
										type='button'
										class='text-muted hover:text-fg h-7 px-2 text-[13px]'
										disabled={saving()}
										onClick={() => setEditing(false)}
									>
										{content.cancel.value}
									</button>
									<button
										type='button'
										class='bg-fg text-canvas inline-flex h-7 items-center px-2.5 text-[13px] hover:opacity-90 disabled:opacity-50'
										disabled={saving()}
										onClick={() => void save()}
									>
										{saving() ? content.saving.value : content.save.value}
									</button>
								</div>
								<div class='mx-auto flex w-full max-w-200 flex-col gap-3 px-[max(1.5rem,var(--shell-inset,0px))] py-6'>
									<h1 class='text-fg text-[26px]/8 font-medium'>{entry().title || entryHeadline(entry())}</h1>
									<div
										class='border-line flex flex-wrap items-center gap-0.5 border px-1 py-1'
										role='toolbar'
										aria-label={content.toolbar.value}
									>
										<For
											each={[
												{ label: content.heading.value, action: () => prefix('## ') },
												{ label: content.bold.value, action: () => wrap('**', '**') },
												{ label: content.italic.value, action: () => wrap('*', '*') },
												{ label: content.code.value, action: () => wrap('`', '`') },
												{ label: content.link.value, action: () => wrap('[', '](url)') },
												{ label: content.bulletList.value, action: () => prefix('- ') },
												{ label: content.numberedList.value, action: () => prefix('1. ') },
												{ label: content.quote.value, action: () => prefix('> ') },
											]}
										>
											{item => (
												<button
													type='button'
													aria-label={item.label}
													class='text-muted hover:text-fg hover:bg-dim h-6 px-1.5 font-mono text-[11px]'
													onClick={() => item.action()}
												>
													{item.label}
												</button>
											)}
										</For>
										<span class='text-faint ps-2 font-mono text-[10px]'>{content.slashHint.value}</span>
									</div>
									<div class='relative flex flex-col gap-1'>
										<textarea
											ref={element => {
												editor = element
											}}
											aria-label={content.editorLabel.value}
											class='border-line text-fg min-h-120 w-full resize-y border bg-transparent p-3 font-mono text-[13px]/6 outline-none select-text'
											value={draft()}
											onInput={event => {
												const value = event.currentTarget.value
												setDraft(value)
												const lineStart = value.lastIndexOf('\n') + 1
												setSlashOpen(value.slice(lineStart) === '/')
											}}
											onKeyDown={event => {
												if (event.key === 'Escape' && slashOpen()) {
													event.preventDefault()
													setSlashOpen(false)
												}
											}}
										/>
										<Show when={slashOpen()}>
											<div
												role='menu'
												aria-label={content.insertBlock.value}
												class='border-line bg-canvas absolute bottom-2 left-2 flex w-64 flex-col border shadow-lg'
											>
												<For
													each={[
														{ label: content.codeBlock.value, snippet: '```\n\n```' },
														{ label: content.callout.value, snippet: '> [!NOTE]\n> ' },
														{ label: content.table.value, snippet: '| | |\n| --- | --- |\n| | |' },
														{ label: content.divider.value, snippet: '\n---\n' },
													]}
												>
													{item => (
														<button
															type='button'
															role='menuitem'
															class='text-fg hover:bg-dim px-2 py-1.5 text-left text-[13px]'
															onClick={() => insertBlock(item.snippet)}
														>
															{item.label}
														</button>
													)}
												</For>
											</div>
										</Show>
									</div>
									<Show when={saveError()}>
										<p role='alert' class='text-red text-xs'>
											{content.saveFailed.value}
										</p>
									</Show>
								</div>
							</div>
						</Show>
					)}
				</Show>
			</Show>
			<Show when={props.failed}>
				<LoadError class='m-6' message={content.loadFailed.value} onRetry={() => props.onRetry()} />
			</Show>
		</Show>
	)
}

const DocsIndex = (props: {
	readonly project: string
	readonly docs: readonly Entry[]
	readonly tickets: readonly Ticket[]
	readonly loading: boolean
	readonly failed: boolean
	readonly onRetry: () => void
}) => {
	const content = useIntlayer('docs')
	const [query, setQuery] = createSignal('')
	const now = () => new Date()
	const matches = (doc: Entry) => {
		const needle = query().trim().toLowerCase()
		if (needle === '') return true
		return `${doc.title} ${doc.body} ${doc.tags.join(' ')}`.toLowerCase().includes(needle)
	}
	const filtered = createMemo(() => props.docs.filter(matches))
	const projectDocs = createMemo(() => filtered().filter(doc => doc.ticketId === undefined))
	const ticketDocs = createMemo(() => {
		const groups = new Map<string, Entry[]>()
		for (const doc of filtered()) {
			if (doc.ticketId === undefined) continue
			groups.set(doc.ticketId, [...(groups.get(doc.ticketId) ?? []), doc])
		}
		return [...groups.entries()]
	})
	const ticketTitle = (id: string) => props.tickets.find(ticket => ticket.id === id)?.title ?? id

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={content.title.value}
				hint={content.hint.value}
				actions={
					<label class='border-line text-muted flex h-7.5 w-56 items-center gap-1.5 border px-2'>
						<Icon svg={Search} class='size-3.5' />
						<input
							type='search'
							aria-label={content.search.value}
							placeholder={content.search.value}
							class='text-fg placeholder:text-faint w-full bg-transparent text-[13px] outline-none'
							onInput={event => setQuery(event.currentTarget.value)}
						/>
					</label>
				}
			/>
			<PageScroll class='pt-5'>
				<Show when={props.failed}>
					<LoadError message={content.loadFailed.value} onRetry={() => props.onRetry()} />
				</Show>
				<Show when={!props.loading} fallback={<RowSkeleton rows={5} />}>
					<section aria-labelledby='docs-project'>
						<div class='flex items-baseline gap-2 pb-1'>
							<h2 id='docs-project' class='text-fg text-[15px] font-medium'>
								{content.projectDocs.value}
							</h2>
							<span class='text-muted font-mono text-[11px]'>
								{content.count({ count: String(projectDocs().length) }).value}
							</span>
						</div>
						<ul>
							<For
								each={projectDocs()}
								fallback={
									<li class='text-muted py-3 text-[13px]'>
										{query().trim() === ''
											? `${content.empty.value} ${content.emptyHint.value}`
											: content.noMatch.value}
									</li>
								}
							>
								{doc => <DocRow project={props.project} doc={doc} now={now()} />}
							</For>
						</ul>
					</section>
					<section class='pt-8' aria-labelledby='docs-tickets'>
						<h2 id='docs-tickets' class='text-fg pb-1 text-[15px] font-medium'>
							{content.underTickets.value}
						</h2>
						<Show
							when={ticketDocs().length > 0}
							fallback={<p class='text-muted py-2 text-[13px]'>{content.noTicketDocs.value}</p>}
						>
							<For each={ticketDocs()}>
								{([ticketId, docs]) => (
									<div class='pt-3'>
										<a href={ticketPath(props.project, ticketId)} class='text-muted hover:text-fg text-xs font-medium'>
											{ticketTitle(ticketId)}
										</a>
										<ul>
											<For each={docs}>{doc => <DocRow project={props.project} doc={doc} now={now()} />}</For>
										</ul>
									</div>
								)}
							</For>
						</Show>
					</section>
				</Show>
			</PageScroll>
		</div>
	)
}

const DocsPage = () => {
	const params = useParams<{ readonly project: string; readonly entry?: string }>()
	const { snapshot, send } = useProjectData(() => params.project)
	const data = () => snapshot().context.data
	const docs = () => (data()?.entries ?? []).filter(entry => entry.kind === 'doc')
	const loading = () => snapshot().matches('loading') || snapshot().matches('idle')
	const failed = () => snapshot().matches('failed')

	return (
		<Show
			when={params.entry}
			fallback={
				<DocsIndex
					project={params.project}
					docs={docs()}
					tickets={data()?.tickets ?? []}
					loading={loading()}
					failed={failed()}
					onRetry={() => send({ type: 'RETRY' })}
				/>
			}
		>
			{reference => (
				<DocDetail
					project={params.project}
					reference={reference()}
					docs={docs()}
					loading={loading()}
					failed={failed()}
					onRetry={() => send({ type: 'RETRY' })}
				/>
			)}
		</Show>
	)
}

export { DocsPage }
