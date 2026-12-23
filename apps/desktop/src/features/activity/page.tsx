import { formatAge, relativeDay } from '@thom/desktop-core/domain/age'
import type { ActivityKind } from '@thom/desktop-core/domain/activity'
import { useParams } from '@solidjs/router'
import { ChevronRight, CornerDownRight } from 'lucide-static'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { digestDays, digestItems } from '_/features/project/digest'
import { useProjectData } from '_/features/project/use-project'
import { Icon } from '_/components/icon'
import { KindLabel } from '_/components/records/kind'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'

type Filter = 'all' | ActivityKind

const timeOf = (date: Date) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' }).format(date)
const dayOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', { weekday: 'short', day: 'numeric', month: 'short' }).format(date)

const ActivityPage = () => {
	const content = useIntlayer('activity')
	const params = useParams<{ readonly project: string }>()
	const { data, loading, failed, retry } = useProjectData(
		() => params.project,
		['entries', 'decisions', 'tickets', 'plans'],
	)
	const [filter, setFilter] = createSignal<Filter>('all')
	const [ticket, setTicket] = createSignal('')
	const [since, setSince] = createSignal<'any' | '24h' | '7d' | '30d'>('any')
	const now = () => new Date()
	const cutoff = () => {
		const days = since() === '24h' ? 1 : since() === '7d' ? 7 : since() === '30d' ? 30 : 0
		return days === 0 ? undefined : now().getTime() - days * 24 * 60 * 60 * 1000
	}

	const filters = () => [
		{ key: 'all' as const, label: content.all.value },
		{ key: 'log' as const, label: content.logs.value },
		{ key: 'handoff' as const, label: content.handoffs.value },
		{ key: 'resolution' as const, label: content.resolutions.value },
		{ key: 'journal' as const, label: content.journal.value },
		{ key: 'doc' as const, label: content.docs.value },
		{ key: 'decision' as const, label: content.decisions.value },
	]

	const items = createMemo(() => {
		const loaded = data()
		if (!loaded) return []
		const all = digestItems(params.project, loaded.entries, loaded.decisions, loaded.tickets, loaded.plans)
		const limit = cutoff()
		return all.filter(
			item =>
				(filter() === 'all' || item.kind === filter()) &&
				(ticket() === '' || item.ticketId === ticket()) &&
				(limit === undefined || item.at.getTime() >= limit),
		)
	})
	const days = createMemo(() => digestDays(items()))
	const dayLabel = (date: Date) => {
		const relative = relativeDay(date, now())
		if (relative === 'today') return content.today.value
		if (relative === 'yesterday') return content.yesterday.value
		return dayOf(date)
	}

	return (
		<div class='flex h-full flex-col'>
			<PageHeader title={content.title.value} hint={content.hint.value} />
			<PageScroll class='pt-3'>
				<div class='border-line flex flex-wrap items-center gap-0.5 border-b pb-2'>
					<For each={filters()}>
						{entry => (
							<button
								type='button'
								aria-pressed={filter() === entry.key ? 'true' : 'false'}
								class='text-muted aria-pressed:bg-canvas aria-pressed:text-fg hover:text-fg px-2 py-1 text-[13px]'
								onClick={() => setFilter(entry.key)}
							>
								{entry.label}
							</button>
						)}
					</For>
					<span class='flex-1' />
					<select
						aria-label={content.ticketFilter.value}
						value={ticket()}
						class='border-field text-muted h-7 border bg-transparent px-1 text-[12px]'
						onChange={event => setTicket(event.currentTarget.value)}
					>
						<option value=''>{content.allTickets.value}</option>
						<For each={data()?.tickets ?? []}>{item => <option value={item.id}>{item.title}</option>}</For>
					</select>
					<select
						aria-label={content.sinceFilter.value}
						value={since()}
						class='border-field text-muted h-7 border bg-transparent px-1 text-[12px]'
						onChange={event => setSince(event.currentTarget.value as 'any' | '24h' | '7d' | '30d')}
					>
						<option value='any'>{content.anyTime.value}</option>
						<option value='24h'>{content.last24h.value}</option>
						<option value='7d'>{content.last7d.value}</option>
						<option value='30d'>{content.last30d.value}</option>
					</select>
				</div>
				<Show when={failed()}>
					<LoadError class='mt-4' message={content.loadFailed.value} onRetry={retry} />
				</Show>
				<Show
					when={data()}
					fallback={
						<Show when={loading()}>
							<RowSkeleton class='pt-4' />
						</Show>
					}
				>
					<Show
						when={days().length > 0}
						fallback={
							<p class='text-muted py-6 text-[13px]'>
								{data() === undefined ? '' : filter() === 'all' ? content.empty.value : content.emptyFiltered.value}
							</p>
						}
					>
						<For each={days()}>
							{day => (
								<section>
									<div class='flex items-center gap-3 pt-4 pb-1'>
										<h2 class='text-strong text-xs font-medium'>{dayLabel(day.date)}</h2>
										<span class='bg-line h-px flex-1' />
									</div>
									<ul>
										<For each={day.items}>
											{item => (
												<li class='border-line flex items-start gap-3 border-b py-2.5'>
													<time
														class='text-faint w-10 shrink-0 font-mono text-[11px]/5'
														datetime={item.at.toISOString()}
													>
														{timeOf(item.at)}
													</time>
													<KindLabel kind={item.kind} class='h-5' />
													<div class='flex min-w-0 flex-1 flex-col gap-1'>
														<a href={item.href ?? item.target?.href} class='text-fg text-[13px]/5 hover:underline'>
															{item.headline}
														</a>
														<Show when={item.target}>
															{target => (
																<a
																	href={target().href}
																	class='text-muted hover:text-fg flex items-center gap-1 text-xs'
																>
																	<Icon svg={CornerDownRight} class='text-faint size-3' />
																	<span class='truncate'>{target().label}</span>
																</a>
															)}
														</Show>
														<Show when={item.detail}>
															{detail => <span class='text-faint font-mono text-[11px]'>{detail()}</span>}
														</Show>
													</div>
													<time class='text-faint shrink-0 font-mono text-[11px]' datetime={item.at.toISOString()}>
														{formatAge(item.at, now())}
													</time>
													<a
														href={item.href ?? item.target?.href}
														aria-label={content.open.value}
														class='text-faint hover:text-fg'
													>
														<Icon svg={ChevronRight} class='size-3.5' />
													</a>
												</li>
											)}
										</For>
									</ul>
								</section>
							)}
						</For>
					</Show>
				</Show>
			</PageScroll>
		</div>
	)
}

export { ActivityPage }
