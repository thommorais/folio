import { type Entry, entryHeadline } from '@thom/desktop-core/domain/entry'
import { excerptOf } from '@thom/desktop-core/domain/excerpt'
import { useNavigate, useParams } from '@solidjs/router'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { journalEntryPath } from '_/app/route-paths'
import { GitBranch } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Gone } from '_/components/states/gone'
import { EntryReader } from '_/features/entries/reader'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { NewEntryForm } from '_/features/entries/new-entry-form'
import { useProjectData } from '_/features/project/use-project'

const dayOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' }).format(date)

const JournalRow = (props: { readonly project: string; readonly entry: Entry }) => (
	<li class='border-line border-b py-4'>
		<div class='flex items-baseline gap-3'>
			<a
				href={journalEntryPath(props.project, props.entry.slug ?? props.entry.id)}
				class='text-fg min-w-0 flex-1 text-[15px] font-medium hover:underline'
			>
				{entryHeadline(props.entry)}
			</a>
			<time class='text-faint shrink-0 font-mono text-[11px]' datetime={props.entry.createdAt.toISOString()}>
				{dayOf(props.entry.createdAt)}
			</time>
		</div>
		<Show when={excerptOf(entryHeadline(props.entry), props.entry.body)}>
			{excerpt => <p class='text-muted line-clamp-2 pt-1 text-[13px]/5 text-pretty'>{excerpt()}</p>}
		</Show>
		<div class='text-faint flex flex-wrap items-center gap-2 pt-1.5 font-mono text-[11px]'>
			<For each={props.entry.tags}>{tag => <span class='border-edge border px-1 py-0.5'>{tag}</span>}</For>
			<Show when={props.entry.branch}>
				{branch => (
					<span class='flex items-center gap-1'>
						<Icon svg={GitBranch} class='size-3' />
						{branch()}
						<Show when={props.entry.pr}> · #{props.entry.pr}</Show>
					</span>
				)}
			</Show>
		</div>
	</li>
)

const JournalPage = () => {
	const content = useIntlayer('journal')
	const params = useParams<{ readonly project: string; readonly entry?: string }>()
	const navigate = useNavigate()
	const [creating, setCreating] = createSignal(false)
	const [tag, setTag] = createSignal('')
	const [branch, setBranch] = createSignal('')
	const { data, loading, failed, retry } = useProjectData(() => params.project, ['entries'])
	const entries = () => (data()?.entries ?? []).filter(entry => entry.kind === 'journal')
	const tags = () => [...new Set(entries().flatMap(entry => entry.tags))].sort()
	const branches = () =>
		[
			...new Set(
				entries()
					.map(entry => entry.branch)
					.filter(value => value !== ''),
			),
		].sort()
	const filtered = () =>
		entries().filter(
			entry => (tag() === '' || entry.tags.includes(tag())) && (branch() === '' || entry.branch === branch()),
		)
	const selected = () =>
		params.entry ? entries().find(item => item.slug === params.entry || item.id === params.entry) : undefined

	return (
		<Show
			when={params.entry}
			fallback={
				<div class='flex h-full flex-col'>
					<PageHeader
						title={content.title.value}
						hint={content.hint.value}
						actions={
							<button
								type='button'
								class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center rounded-[5px] border px-2 text-[13px]'
								onClick={() => setCreating(true)}
							>
								{content.newEntry.value}
							</button>
						}
					/>
					<PageScroll class='max-w-190 pt-4'>
						<Show when={creating()}>
							<NewEntryForm
								project={params.project}
								kind='journal'
								heading={content.newEntry.value}
								onCancel={() => setCreating(false)}
								onCreated={entry => {
									setCreating(false)
									retry()
									navigate(journalEntryPath(params.project, entry.slug ?? entry.id))
								}}
							/>
						</Show>
						<Show when={failed()}>
							<LoadError message={content.loadFailed.value} onRetry={retry} />
						</Show>
						<Show when={!loading()} fallback={<RowSkeleton rows={5} />}>
							<div class='border-line flex items-center gap-2 border-b pb-2'>
								<select
									aria-label={content.filterTag.value}
									value={tag()}
									class='border-field text-muted h-7 border bg-transparent px-1 text-[12px]'
									onChange={event => setTag(event.currentTarget.value)}
								>
									<option value=''>{content.allTags.value}</option>
									<For each={tags()}>{value => <option value={value}>{value}</option>}</For>
								</select>
								<select
									aria-label={content.filterBranch.value}
									value={branch()}
									class='border-field text-muted h-7 border bg-transparent px-1 text-[12px]'
									onChange={event => setBranch(event.currentTarget.value)}
								>
									<option value=''>{content.allBranches.value}</option>
									<For each={branches()}>{value => <option value={value}>{value}</option>}</For>
								</select>
							</div>
							<ul>
								<For
									each={filtered()}
									fallback={
										<li class='text-muted py-3 text-[13px]'>
											{content.empty.value} {content.emptyHint.value}
										</li>
									}
								>
									{entry => <JournalRow project={params.project} entry={entry} />}
								</For>
							</ul>
						</Show>
					</PageScroll>
				</div>
			}
		>
			<Show when={!loading()} fallback={<RowSkeleton class='p-6' rows={6} />}>
				<Show when={selected()}>
					{entry => (
						<EntryReader
							entry={entry()}
							kindLabel={content.kind.value}
							backHref={journalEntryPath(params.project)}
							backLabel={content.backToJournal.value}
							cli={`folio journal show ${entry().slug ?? entry().id} --project ${params.project}`}
							onThisPage={content.onThisPage.value}
							updated={age => content.updated({ age }).value}
							underTicket={id => content.underTicket({ id }).value}
							now={new Date()}
						/>
					)}
				</Show>
				<Show when={!selected()}>
					<Gone
						title={content.goneTitle.value}
						detail={content.goneDetail.value}
						backLabel={content.backToJournal.value}
						backHref={journalEntryPath(params.project)}
					/>
				</Show>
			</Show>
		</Show>
	)
}

export { JournalPage }
