import type { SearchKind } from '@thom/desktop-core/domain/search'
import { groupHits } from '@thom/desktop-core/domain/search'
import { useLocation, useNavigate } from '@solidjs/router'
import { createEffect, createSignal, For, Show, untrack } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useSearch } from './use-search'
import { dataRevision } from '_/app/refresh'
import { searchPath } from '_/app/route-paths'
import { MagnifyingGlass as Search } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { hrefOf } from './palette'

const FILTERS: readonly SearchKind[] = ['ticket', 'plan', 'doc', 'journal', 'decision', 'knowledge']

const SearchPage = () => {
	const page = useIntlayer('search-page')
	const labels = useIntlayer('search')
	const records = useIntlayer('records')
	const { search, hits, pending, failed } = useSearch()
	const location = useLocation()
	const navigate = useNavigate()
	const initial = new URLSearchParams(untrack(() => location.search))
	const initialKind = FILTERS.find(kind => kind === initial.get('kind'))
	const [query, setQuery] = createSignal(initial.get('q') ?? '')
	const [kind, setKind] = createSignal<SearchKind | undefined>(initialKind)
	let synced = false

	createEffect(
		() => location.search,
		search => {
			if (!synced) {
				synced = true
				return
			}
			const params = new URLSearchParams(search)
			setQuery(params.get('q') ?? '')
			setKind(FILTERS.find(kind => kind === params.get('kind')))
		},
	)

	createEffect(
		() => [query(), kind(), dataRevision()] as const,
		([text, selected]) => {
			navigate(searchPath(text, selected), { replace: true })
			search(text, selected)
		},
	)

	const groups = () => groupHits(hits())

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={page.title.value}
				hint={hits().length === 1 ? page.oneResult.value : page.hint({ count: String(hits().length) }).value}
				class='pr-3'
			/>
			<PageScroll class='max-w-215 pt-4'>
				<label class='border-line focus-within:outline-blue flex h-10 items-center gap-2 border px-3 focus-within:outline-2 focus-within:-outline-offset-1'>
					<Icon svg={Search} class='text-muted size-4' />
					<input
						type='search'
						aria-label={page.placeholder.value}
						placeholder={page.placeholder.value}
						value={query()}
						autofocus
						class='text-fg placeholder:text-faint focus-bare w-full bg-transparent text-[15px]'
						onInput={event => setQuery(event.currentTarget.value)}
					/>
				</label>
				<div class='border-line flex flex-wrap items-center gap-0.5 border-b pt-2 pb-2'>
					<For each={['all', ...FILTERS] as const}>
						{key => (
							<button
								type='button'
								aria-pressed={kind() === (key === 'all' ? undefined : key) ? 'true' : 'false'}
								class='text-muted aria-pressed:bg-canvas aria-pressed:text-fg hover:text-fg px-2 py-1 text-[13px]'
								onClick={() => setKind(key === 'all' ? undefined : key)}
							>
								{key === 'all'
									? page.all.value
									: key === 'ticket'
										? page.tickets.value
										: key === 'plan'
											? page.plans.value
											: key === 'doc'
												? page.docs.value
												: key === 'journal'
													? page.journal.value
													: key === 'decision'
														? page.decisions.value
														: page.knowledge.value}
							</button>
						)}
					</For>
				</div>

				<Show
					when={query().trim() !== ''}
					fallback={
						<div class='px-1 py-10'>
							<h2 class='text-strong text-[15px] font-semibold'>{page.emptyTitle.value}</h2>
							<p class='text-muted max-w-96 pt-1 text-[13px] text-pretty'>{page.emptyDetail.value}</p>
						</div>
					}
				>
					<Show when={!pending()} fallback={<p class='text-muted px-1 py-6 text-[13px]'>{page.searching.value}</p>}>
						<Show when={!failed()} fallback={<p class='text-red px-1 py-6 text-[13px]'>{page.loadFailed.value}</p>}>
							<Show
								when={hits().length > 0}
								fallback={<p class='text-muted px-1 py-6 text-[13px]'>{page.noResults.value}</p>}
							>
								<For each={groups()}>
									{group => (
										<section class='pt-4'>
											<h2 class='text-muted pb-1 text-[11px]'>{labels.kinds[group.kind].value}</h2>
											<ul>
												<For each={group.hits}>
													{hit => (
														<li class='border-line border-b py-2.5'>
															<div class='flex items-baseline gap-2'>
																<Show
																	when={hrefOf(hit)}
																	fallback={<span class='text-fg text-[15px]'>{hit.title}</span>}
																>
																	{href => (
																		<a href={href()} class='text-fg text-[15px] hover:underline'>
																			{hit.title}
																		</a>
																	)}
																</Show>
																<span class='text-faint font-mono text-[11px]'>
																	{hit.projectSlug ?? labels.kinds[hit.kind].value}
																</span>
																<Show when={hit.archived}>
																	<span class='text-faint border-edge border px-1 font-mono text-[10px]'>
																		{records.archivedTag.value}
																	</span>
																</Show>
															</div>
															<Show when={hit.snippet}>
																<p class='text-muted pt-0.5 text-xs text-pretty'>{hit.snippet}</p>
															</Show>
														</li>
													)}
												</For>
											</ul>
										</section>
									)}
								</For>
							</Show>
						</Show>
					</Show>
				</Show>
			</PageScroll>
		</div>
	)
}

export { SearchPage }
