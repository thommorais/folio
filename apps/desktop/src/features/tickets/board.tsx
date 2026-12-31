import type { Ticket, TicketStatus } from '@thom/desktop-core/domain/ticket'
import { createEffect, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { StatusGlyph } from '_/components/records/status'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { WayfinderChip } from '_/components/records/wayfinder'
import { DropPanel } from '_/components/ui/drop-panel'
import { createHighlight } from '_/components/ui/highlight'
import { useFocusParam } from './focus-param'

const COLUMNS = ['open', 'in_progress', 'blocked', 'pending', 'done'] as const

type BoardViewProps = {
	readonly project: string
	readonly tickets: readonly Ticket[]
	readonly loading: boolean
	readonly selected?: string
	readonly onMove: (ticket: Ticket, status: TicketStatus) => void
	readonly error?: boolean
}

const BoardCard = (props: {
	readonly project: string
	readonly ticket: Ticket
	readonly parent?: Ticket
	readonly selected: boolean
	readonly highlight?: 'arrive' | 'change'
	readonly onMove: (ticket: Ticket, status: TicketStatus) => void
}) => {
	const { hrefOf } = useFocusParam()
	const [dragging, setDragging] = createSignal(false)
	const records = useIntlayer('records')

	return (
		<li
			draggable='true'
			data-highlight={props.highlight}
			onDragStart={event => {
				event.dataTransfer?.setData('text/plain', props.ticket.slug)
				setDragging(true)
			}}
			onDragEnd={() => setDragging(false)}
			class={`hover:border-fg rounded-lg border transition-colors ${props.selected ? 'border-fg bg-dim' : 'border-line bg-raised'} ${dragging() ? 'opacity-40' : ''}`}
		>
			<a
				href={hrefOf(props.project, props.ticket.slug)}
				data-card={props.ticket.slug}
				aria-current={props.selected ? 'true' : undefined}
				class='flex scroll-mr-168 flex-col gap-1 p-2.5'
			>
				<Show when={props.parent}>
					{parent => <span class='text-faint truncate text-[11px]'>↰ {parent().title}</span>}
				</Show>
				<span class='text-fg line-clamp-2 text-[13px] font-medium'>{props.ticket.title}</span>
				<span class='flex flex-wrap gap-1'>
					<Show when={props.ticket.wayfinder}>{kind => <WayfinderChip kind={kind()} />}</Show>
					<For each={props.ticket.tags}>
						{tag => <span class='border-line text-muted border px-1 font-mono text-[10px]'>{tag}</span>}
					</For>
				</span>
			</a>
			<select
				aria-label={`Status for ${props.ticket.title}`}
				class='text-muted border-field mx-2.5 mb-2 h-6 w-[calc(100%-1.25rem)] border bg-transparent px-1 font-mono text-[10px]'
				onChange={event => props.onMove(props.ticket, event.currentTarget.value as TicketStatus)}
			>
				<For each={['open', 'in_progress', 'blocked', 'pending', 'done'] as const}>
					{status => (
						<option value={status} selected={props.ticket.status === status}>
							{records.statuses[status].value}
						</option>
					)}
				</For>
			</select>
		</li>
	)
}

const BoardView = (props: BoardViewProps) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')
	const [over, setOver] = createSignal<TicketStatus>()
	const place = (ticket: Ticket) => `${ticket.id}:${ticket.status}`
	const shown = () => (props.loading ? undefined : props.tickets.filter(ticket => !ticket.archived))
	const arrived = createHighlight(() => shown()?.map(ticket => ticket.id))
	const moved = createHighlight(() => shown()?.map(place))
	const highlightOf = (ticket: Ticket) => (arrived(ticket.id) ? 'arrive' : moved(place(ticket)) ? 'change' : undefined)
	const storageKey = (project: string) => `folio.board.columns.${project}`
	const readHidden = (project: string): ReadonlySet<TicketStatus> => {
		try {
			const stored = JSON.parse(window.localStorage.getItem(storageKey(project)) ?? '[]') as unknown
			return new Set(
				Array.isArray(stored)
					? stored.filter((value): value is (typeof COLUMNS)[number] =>
							COLUMNS.includes(value as (typeof COLUMNS)[number]),
						)
					: [],
			)
		} catch {
			return new Set<TicketStatus>()
		}
	}
	const [hidden, setHidden] = createSignal<ReadonlySet<TicketStatus>>(new Set<TicketStatus>())
	createEffect(
		() => props.project,
		project => {
			setHidden(readHidden(project))
		},
	)
	const toggleColumn = (status: TicketStatus) => {
		const next = new Set(hidden())
		if (next.has(status)) next.delete(status)
		else next.add(status)
		setHidden(next)
		window.localStorage.setItem(storageKey(props.project), JSON.stringify([...next]))
	}
	const byStatus = (status: (typeof COLUMNS)[number]) => props.tickets.filter(ticket => ticket.status === status)
	const drop = (event: DragEvent, status: TicketStatus) => {
		event.preventDefault()
		setOver(undefined)
		const slug = event.dataTransfer?.getData('text/plain') ?? ''
		const ticket = props.tickets.find(item => item.slug === slug)
		if (ticket !== undefined && ticket.status !== status) props.onMove(ticket, status)
	}
	const parentOf = (ticket: Ticket) =>
		ticket.parentId === undefined ? undefined : props.tickets.find(item => item.id === ticket.parentId)

	return (
		<div class='flex h-full min-w-0 flex-1 flex-col'>
			<div class='border-line flex h-12 shrink-0 items-center border-b px-4'>
				<DropPanel
					label={content.columnsHint.value}
					class='w-44 p-1'
					trigger={({ open, toggle }) => (
						<button
							type='button'
							aria-expanded={open() ? 'true' : 'false'}
							class='border-line text-muted hover:text-fg inline-flex h-7 items-center border px-2 text-[12px]'
							onClick={toggle}
						>
							{content.columns.value}
						</button>
					)}
				>
					<For each={COLUMNS}>
						{status => (
							<label class='text-fg hover:bg-dim flex items-center gap-2 px-2 py-1 text-[13px]'>
								<input type='checkbox' checked={!hidden().has(status)} onChange={() => toggleColumn(status)} />
								{records.statuses[status].value}
							</label>
						)}
					</For>
				</DropPanel>
			</div>
			<Show when={props.error}>
				<p role='alert' class='text-red px-4 pt-3 text-xs'>
					{content.moveFailed.value}
				</p>
			</Show>
			<div
				class={`flex min-h-0 flex-1 gap-3 overflow-x-auto p-4 motion-safe:scroll-smooth ${props.selected === undefined ? '' : 'pr-168'}`}
			>
				<Show when={!props.loading} fallback={<RowSkeleton class='w-full' rows={6} />}>
					<For each={COLUMNS.filter(status => !hidden().has(status))}>
						{status => (
							<section
								class={`flex w-56 shrink-0 flex-col gap-2 border ${over() === status ? 'border-fg border-2' : 'border-transparent'}`}
								aria-label={records.statuses[status].value}
								onDragOver={event => {
									event.preventDefault()
									setOver(status)
								}}
								onDragLeave={() => setOver(undefined)}
								onDrop={event => drop(event, status)}
							>
								<div class='flex items-center gap-2'>
									<StatusGlyph status={status} />
									<h2 class='text-strong text-[13px] font-medium'>{records.statuses[status].value}</h2>
									<span class='text-muted font-mono text-[11px]'>{String(byStatus(status).length)}</span>
								</div>
								<ul class='flex flex-col gap-2'>
									<For each={byStatus(status)}>
										{ticket => (
											<BoardCard
												project={props.project}
												ticket={ticket}
												parent={parentOf(ticket)}
												selected={ticket.slug === props.selected}
												highlight={highlightOf(ticket)}
												onMove={props.onMove}
											/>
										)}
									</For>
									<Show when={byStatus(status).length === 0}>
										<li class='border-line text-faint flex h-10 items-center justify-center border border-dashed text-[11px]'>
											{content.emptyColumn.value}
										</li>
									</Show>
								</ul>
							</section>
						)}
					</For>
				</Show>
			</div>
		</div>
	)
}

export { BoardView }
