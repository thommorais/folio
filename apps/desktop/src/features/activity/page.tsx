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
	const { snapshot, send } = useProjectData(() => params.project)
	const [filter, setFilter] = createSignal<Filter>('all')
	const now = () => new Date()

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
		const loaded = snapshot().context.data
		if (!loaded) return []
		const all = digestItems(params.project, loaded.entries, loaded.decisions, loaded.tickets, loaded.plans)
		return filter() === 'all' ? all : all.filter(item => item.kind === filter())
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
				</div>
				<Show when={snapshot().matches('failed')}>
					<LoadError class='mt-4' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show
					when={snapshot().context.data}
					fallback={
						<Show when={snapshot().matches('loading')}>
							<RowSkeleton class='pt-4' />
						</Show>
					}
				>
					<Show
						when={days().length > 0}
						fallback={
							<p class='text-muted py-6 text-[13px]'>
								{snapshot().context.data === undefined
									? ''
									: filter() === 'all'
										? content.empty.value
										: content.emptyFiltered.value}
							</p>
						}
					>
						<For each={days()}>
							{day => (
								<section>
									<div class='flex items-center gap-3 pt-4 pb-1'>
										<h2 class='text-fg text-xs font-medium'>{dayLabel(day.date)}</h2>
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
