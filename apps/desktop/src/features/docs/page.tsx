import { formatAge } from '@thom/desktop-core/domain/age'
import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import { excerptOf } from '@thom/desktop-core/domain/excerpt'
import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { useNavigate, useParams } from '@solidjs/router'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { docPath, ticketPath } from '_/app/route-paths'
import { MagnifyingGlass as Search } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Gone } from '_/components/states/gone'
import { NewEntryForm } from '_/features/entries/new-entry-form'
import { EntryReader } from '_/features/entries/reader'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { useProjectData } from '_/features/project/use-project'
import { DocumentEditor } from './document-editor'
import { useDocumentEditor } from './use-document-editor'

const DocRow = (props: { readonly project: string; readonly doc: Entry; readonly now: Date }) => {
	const content = useIntlayer('docs')
	const title = () => entryHeadline(props.doc)

	return (
		<li class='border-line border-b py-3'>
			<a href={docPath(props.project, props.doc.slug)} class='text-fg block text-[13px] font-medium hover:underline'>
				{title()}
			</a>
			<Show when={excerptOf(title(), props.doc.body)}>
				{excerpt => <p class='text-muted line-clamp-2 text-xs text-pretty'>{excerpt()}</p>}
			</Show>
			<div class='text-faint flex flex-wrap items-center gap-2 pt-1 font-mono text-[11px]'>
				<Show when={props.doc.slug}>{slug => <span class='border-edge border px-1 py-0.5'>{slug()}</span>}</Show>
				<span>{content.updated({ age: formatAge(props.doc.updatedAt, props.now) }).value}</span>
				<Show when={props.doc.createdBy}>
					{author => (
						<>
							<span>·</span>
							<span>{author()}</span>
						</>
					)}
				</Show>
				<For each={props.doc.tags}>{tag => <span class='border-edge border px-1 py-0.5'>{tag}</span>}</For>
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
	readonly onSaved: (project: string, entry: Entry) => void
}) => {
	const content = useIntlayer('docs')
	const editor = useDocumentEditor(props.project, props.onSaved)
	const current = () => props.docs.find(entry => entry.slug === props.reference || entry.id === props.reference)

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
							when={editor.editing()}
							fallback={
								<EntryReader
									entry={entry()}
									kindLabel={content.kind.value}
									backHref={docPath(props.project)}
									backLabel={content.backToDocs.value}
									cli={`folio doc show ${entry().slug ?? entry().id} --project ${props.project}`}
									onThisPage={content.onThisPage.value}
									updated={age => content.updated({ age }).value}
									underTicket={id => content.underTicket({ id }).value}
									now={new Date()}
									actions={
										<button
											type='button'
											class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 items-center rounded-[5px] border px-2 text-[13px]'
											onClick={() => editor.start(entry())}
										>
											{content.edit.value}
										</button>
									}
								/>
							}
						>
							<DocumentEditor project={props.project} entry={entry()} editor={editor} />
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
	const navigate = useNavigate()
	const [query, setQuery] = createSignal('')
	const [creating, setCreating] = createSignal(false)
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
					<div class='flex items-center gap-2'>
						<label class='border-line text-muted focus-within:outline-blue flex h-7.5 w-56 items-center gap-1.5 border px-2 focus-within:outline-2 focus-within:-outline-offset-1'>
							<Icon svg={Search} class='size-3.5' />
							<input
								type='search'
								aria-label={content.search.value}
								placeholder={content.search.value}
								class='text-fg placeholder:text-faint focus-bare w-full bg-transparent text-[13px]'
								onInput={event => setQuery(event.currentTarget.value)}
							/>
						</label>
						<button
							type='button'
							class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2 text-[13px]'
							onClick={() => setCreating(true)}
						>
							{content.newDoc.value}
						</button>
					</div>
				}
			/>
			<PageScroll class='pt-5'>
				<Show when={creating()}>
					<NewEntryForm
						project={props.project}
						kind='doc'
						heading={content.newDoc.value}
						onCancel={() => setCreating(false)}
						onCreated={entry => {
							setCreating(false)
							props.onRetry()
							navigate(docPath(props.project, entry.slug ?? entry.id))
						}}
					/>
				</Show>
				<Show when={props.failed}>
					<LoadError message={content.loadFailed.value} onRetry={() => props.onRetry()} />
				</Show>
				<Show when={!props.loading} fallback={<RowSkeleton rows={5} />}>
					<section aria-labelledby='docs-project'>
						<div class='flex items-baseline gap-2 pb-1'>
							<h2 id='docs-project' class='text-strong text-[15px] font-semibold'>
								{content.projectDocs.value}
							</h2>
							<span class='text-muted font-mono text-[11px]'>
								{projectDocs().length === 1
									? content.oneDoc.value
									: content.count({ count: String(projectDocs().length) }).value}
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
						<h2 id='docs-tickets' class='text-strong pb-1 text-[15px] font-medium'>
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
	const { data, loading, failed, retry, send } = useProjectData(() => params.project, ['entries', 'tickets'])
	const docs = () => (data()?.entries ?? []).filter(entry => entry.kind === 'doc')
	const selection = createMemo(() => (params.entry ? { project: params.project, reference: params.entry } : undefined))

	return (
		<Show
			keyed
			when={selection()}
			fallback={
				<DocsIndex
					project={params.project}
					docs={docs()}
					tickets={data()?.tickets ?? []}
					loading={loading()}
					failed={failed()}
					onRetry={retry}
				/>
			}
		>
			{selected => (
				<DocDetail
					project={selected.project}
					reference={selected.reference}
					onSaved={(project, entry) => send({ type: 'ENTRY_SAVED', project, entry })}
					docs={docs()}
					loading={loading()}
					failed={failed()}
					onRetry={retry}
				/>
			)}
		</Show>
	)
}

export { DocsPage }
