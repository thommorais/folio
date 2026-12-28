import type { ActivityKind } from '@thom/desktop-core/domain/activity'
import { relativeDay } from '@thom/desktop-core/domain/age'
import type { Entry } from '@thom/desktop-core/domain/entry'
import { useParams } from '@solidjs/router'
import { createEffect, createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { ArrowUp, PencilSimple } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Button } from '_/components/ui/button'
import { FilterSelect } from '_/components/ui/filter-select'
import { digestDays, digestItems } from '_/features/project/digest'
import { useProjectData } from '_/features/project/use-project'
import { ActivityRow } from './activity-row'
import { WriteLogForm } from './write-log-form'

type Filter = 'all' | ActivityKind
type Since = 'any' | '24h' | '7d' | '30d'

const COLUMN = 'mx-auto w-full max-w-[908px] px-[max(1.5rem,var(--shell-inset,0px))]'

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
	const [since, setSince] = createSignal<Since>('any')
	const [known, setKnown] = createSignal<ReadonlySet<string>>()
	const [opened, setOpened] = createSignal<ReadonlySet<string>>(new Set())
	const [writing, setWriting] = createSignal(false)
	let scroller: HTMLDivElement | undefined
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

	const records = createMemo(() => {
		const loaded = data()
		return loaded === undefined
			? undefined
			: digestItems(params.project, loaded.entries, loaded.decisions, loaded.tickets, loaded.plans)
	})

	createEffect(
		() => records(),
		loaded => {
			if (loaded === undefined) {
				setKnown(undefined)
				setOpened(new Set<string>())
				setTicket('')
				setWriting(false)
				return
			}
			setKnown(previous => previous ?? new Set(loaded.map(item => item.id)))
		},
	)

	const matching = createMemo(() => {
		const limit = cutoff()
		return (records() ?? []).filter(
			item =>
				(filter() === 'all' || item.kind === filter()) &&
				(ticket() === '' || item.ticketId === ticket()) &&
				(limit === undefined || item.at.getTime() >= limit),
		)
	})
	const isKnown = (id: string) => known()?.has(id) !== false
	const arrived = createMemo(() => matching().filter(item => !isKnown(item.id)).length)
	const days = createMemo(() => digestDays(matching().filter(item => isKnown(item.id))))

	const reveal = () => {
		setKnown(new Set((records() ?? []).map(item => item.id)))
		if (scroller) scroller.scrollTop = 0
	}
	const toggle = (id: string) =>
		setOpened(previous => new Set(previous.has(id) ? [...previous].filter(item => item !== id) : [...previous, id]))
	const logged = (entry: Entry) => {
		setKnown(previous => new Set([...(previous ?? []), `entry:${entry.id}`]))
		setWriting(false)
		retry()
	}

	const sinceLabels = (): Record<Since, string> => ({
		any: content.anyTime.value,
		'24h': content.last24h.value,
		'7d': content.last7d.value,
		'30d': content.last30d.value,
	})
	const tickets = () => data()?.tickets ?? []
	const selectedTicket = () => tickets().find(item => item.id === ticket())
	const dayLabel = (date: Date) => {
		const relative = relativeDay(date, now())
		if (relative === 'today') return content.today.value
		if (relative === 'yesterday') return content.yesterday.value
		return dayOf(date)
	}

	return (
		<div class='flex h-full flex-col'>
			<header data-tauri-drag-region class={`${COLUMN} shrink-0`}>
				<div data-tauri-drag-region class='flex h-14 items-center justify-between gap-3'>
					<h1 class='text-strong text-[18px]/6 font-semibold'>{content.title.value}</h1>
					<Button
						tone='outline'
						aria-expanded={writing() ? 'true' : 'false'}
						disabled={tickets().length === 0}
						onClick={() => setWriting(shown => !shown)}
					>
						<Icon svg={PencilSimple} />
						{content.writeLog.value}
					</Button>
				</div>
				<div class='border-line flex flex-wrap items-center gap-1.5 border-b pb-2.5'>
					<div role='group' aria-label={content.kindFilter.value} class='bg-dim flex flex-wrap gap-0.5 rounded-md p-0.5'>
						<For each={filters()}>
							{entry => (
								<button
									type='button'
									aria-pressed={filter() === entry.key ? 'true' : 'false'}
									class='text-muted aria-pressed:bg-canvas aria-pressed:text-fg hover:text-fg rounded-[4px] px-2 py-1 text-xs aria-pressed:shadow-sm'
									onClick={() => setFilter(entry.key)}
								>
									{entry.label}
								</button>
							)}
						</For>
					</div>
					<FilterSelect
						name={content.ticketFilter.value}
						value={ticket()}
						valueLabel={selectedTicket()?.title ?? content.allTickets.value}
						onChange={setTicket}
					>
						<option value=''>{content.allTickets.value}</option>
						<For each={tickets()}>{item => <option value={item.id}>{item.title}</option>}</For>
					</FilterSelect>
					<FilterSelect
						name={content.sinceFilter.value}
						value={since()}
						valueLabel={sinceLabels()[since()]}
						onChange={value => setSince(value as Since)}
					>
						<option value='any'>{content.anyTime.value}</option>
						<option value='24h'>{content.last24h.value}</option>
						<option value='7d'>{content.last7d.value}</option>
						<option value='30d'>{content.last30d.value}</option>
					</FilterSelect>
				</div>
			</header>
			<div
				ref={element => {
					scroller = element
				}}
				class='min-h-0 flex-1 overflow-y-auto'
			>
				<div class={`${COLUMN} pb-16`}>
					<Show when={writing()}>
						<WriteLogForm
							project={params.project}
							tickets={tickets()}
							ticket={selectedTicket()?.slug}
							onCreated={logged}
							onCancel={() => setWriting(false)}
						/>
					</Show>
					<Show when={arrived() > 0}>
						<div class='pointer-events-none sticky top-3 z-10 flex h-0 justify-center'>
							<button
								type='button'
								class='folio-primary pointer-events-auto inline-flex h-6 items-center gap-1.5 px-2.5 text-xs hover:brightness-95'
								onClick={reveal}
							>
								<Icon svg={ArrowUp} class='size-3' />
								{content.newItems({ count: String(arrived()) }).value}
							</button>
						</div>
					</Show>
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
									{filter() === 'all' ? content.empty.value : content.emptyFiltered.value}
								</p>
							}
						>
							<For each={days()} keyed={day => day.day}>
								{day => (
									<section>
										<div class='flex items-center gap-3 pt-4 pb-2'>
											<h2 class='text-strong text-xs font-medium'>{dayLabel(day().date)}</h2>
											<span class='bg-line h-px flex-1' />
										</div>
										<ul>
											<For each={day().items} keyed={item => item.id}>
												{item => (
													<ActivityRow
														item={item()}
														open={opened().has(item().id)}
														onToggle={() => toggle(item().id)}
													/>
												)}
											</For>
										</ul>
									</section>
								)}
							</For>
						</Show>
					</Show>
				</div>
			</div>
		</div>
	)
}

export { ActivityPage }
