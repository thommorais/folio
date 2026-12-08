import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { Plus } from 'lucide-static'
import { ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { StatusGlyph } from '_/components/records/status'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { WayfinderChip } from '_/components/records/wayfinder'
import { Button } from '_/components/ui/button'
import { Segmented } from '_/components/ui/segmented'
import { useFocusParam } from './focus-param'

const COLUMNS = ['open', 'in_progress', 'blocked', 'pending', 'done'] as const

type BoardViewProps = {
	readonly project: string
	readonly tickets: readonly Ticket[]
	readonly loading: boolean
	readonly onOpen: (ticket: Ticket) => void
	readonly onNew: () => void
	readonly onView: (view: 'list' | 'board' | 'map') => void
}

const BoardCard = (props: { readonly project: string; readonly ticket: Ticket; readonly parent?: Ticket }) => {
	const { focus } = useFocusParam()

	return (
		<li class='border-line hover:border-fg border'>
			<a href={ticketPath(props.project, props.ticket.slug, focus())} class='flex flex-col gap-1 p-2.5'>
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
		</li>
	)
}

const BoardView = (props: BoardViewProps) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')
	const byStatus = (status: (typeof COLUMNS)[number]) => props.tickets.filter(ticket => ticket.status === status)
	const parentOf = (ticket: Ticket) =>
		ticket.parentId === undefined ? undefined : props.tickets.find(item => item.id === ticket.parentId)

	return (
		<div class='flex h-full flex-col'>
			<header
				data-tauri-drag-region
				class='border-line flex h-12 shrink-0 items-center justify-between border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
			>
				<h1 class='text-fg text-[15px] font-medium'>{content.title.value}</h1>
				<div class='flex items-center gap-2'>
					<Segmented.Root defaultValue='board'>
						<Segmented.List aria-label={content.views.value}>
							<Segmented.Trigger value='list' onClick={() => props.onView('list')}>
								{content.list.value}
							</Segmented.Trigger>
							<Segmented.Trigger value='board'>{content.board.value}</Segmented.Trigger>
							<Segmented.Trigger value='map' onClick={() => props.onView('map')}>
								{content.map.value}
							</Segmented.Trigger>
						</Segmented.List>
					</Segmented.Root>
					<Button tone='primary' onClick={() => props.onNew()}>
						<Icon svg={Plus} />
						{content.newTicket.value}
					</Button>
				</div>
			</header>
			<div class='flex min-h-0 flex-1 gap-3 overflow-x-auto p-4'>
				<Show when={!props.loading} fallback={<RowSkeleton class='w-full' rows={6} />}>
					<For each={COLUMNS}>
						{status => (
							<section class='flex w-56 shrink-0 flex-col gap-2' aria-label={records.statuses[status].value}>
								<div class='flex items-center gap-2'>
									<StatusGlyph status={status} />
									<h2 class='text-fg text-[13px] font-medium'>{records.statuses[status].value}</h2>
									<span class='text-muted font-mono text-[11px]'>{String(byStatus(status).length)}</span>
								</div>
								<ul class='flex flex-col gap-2'>
									<For each={byStatus(status)}>
										{ticket => <BoardCard project={props.project} ticket={ticket} parent={parentOf(ticket)} />}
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
