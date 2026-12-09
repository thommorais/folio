import { isDecisionTicket, isTerminal, type Ticket, ticketAncestry } from '@thom/desktop-core/domain/ticket'
import { Plus } from 'lucide-static'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { StatusGlyph } from '_/components/records/status'
import { WayfinderChip } from '_/components/records/wayfinder'
import { Button } from '_/components/ui/button'
import { Segmented } from '_/components/ui/segmented'
import { useFocusParam } from './focus-param'

type TicketView = 'list' | 'board' | 'map'

type MapViewProps = {
	readonly project: string
	readonly tickets: readonly Ticket[]
	readonly root?: Ticket
	readonly onNew: () => void
	readonly onView: (view: TicketView) => void
}

const Node = (props: {
	readonly project: string
	readonly ticket: Ticket
	readonly root?: boolean
	readonly dimmed?: boolean
	readonly onHover: () => void
}) => {
	const { focus } = useFocusParam()

	return (
		<a
			href={ticketPath(props.project, props.ticket.slug, focus())}
			data-node={props.ticket.id}
			onMouseEnter={() => props.onHover()}
			class={`flex w-56 flex-col gap-1 border p-3 transition-opacity ${props.dimmed ? 'opacity-40' : ''} ${props.root ? 'border-amber border-2' : 'border-line hover:border-fg'}`}
		>
			<span class='flex items-center gap-1.5'>
				<StatusGlyph status={props.ticket.status} />
				<Show when={props.ticket.wayfinder}>{kind => <WayfinderChip kind={kind()} />}</Show>
			</span>
			<span class='text-fg line-clamp-2 text-[13px] font-medium'>{props.ticket.title}</span>
			<Show when={props.ticket.note}>
				<span class='text-muted line-clamp-1 text-xs'>{props.ticket.note}</span>
			</Show>
		</a>
	)
}

const MapView = (props: MapViewProps) => {
	const content = useIntlayer('tickets')
	const records = useIntlayer('records')
	const [hovered, setHovered] = createSignal<string>()
	const hoveredPath = createMemo(() => {
		const id = hovered()
		return id === undefined ? undefined : new Set([id, ...ticketAncestry(props.tickets, id).map(ticket => ticket.id)])
	})
	const dimmed = (ticket: Ticket) => hoveredPath()?.has(ticket.id) === false
	const root = () => props.root ?? props.tickets.find(ticket => ticket.wayfinder === 'map')
	const children = () => {
		const current = root()
		return current === undefined ? [] : props.tickets.filter(ticket => ticket.parentId === current.id)
	}
	const unfinishedBlocker = (ticket: Ticket): boolean =>
		ticket.dependsOn.some(id => {
			const blocker = props.tickets.find(candidate => candidate.id === id)
			return blocker !== undefined && !isTerminal(blocker.status)
		})
	const takeable = () =>
		children().filter(ticket => (ticket.status === 'open' || ticket.status === 'pending') && !unfinishedBlocker(ticket))
	const blocked = () => children().filter(ticket => ticket.status === 'blocked' || unfinishedBlocker(ticket))
	const claimed = () => children().filter(ticket => ticket.status === 'in_progress')
	const decisions = () => children().filter(ticket => isDecisionTicket(ticket) && isTerminal(ticket.status))
	const out = () => children().filter(ticket => ticket.status === 'cancelled')

	const FrontierGroup = (group: { readonly title: string; readonly tickets: readonly Ticket[] }) => (
		<section class='border-line flex flex-col gap-1 border-b pb-3'>
			<div class='flex items-center gap-2'>
				<h2 class='text-fg text-[13px] font-medium'>{group.title}</h2>
				<span class='text-muted font-mono text-[11px]'>{String(group.tickets.length)}</span>
			</div>
			<Show
				when={group.tickets.length > 0}
				fallback={<p class='text-faint text-[11px]'>{content.nothingHere.value}</p>}
			>
				<ul class='flex flex-col'>
					<For each={group.tickets}>
						{ticket => (
							<li>
								<a
									href={ticketPath(props.project, ticket.slug)}
									class='hover:bg-dim/60 flex items-center gap-2 px-1.5 py-1 text-[13px]'
								>
									<StatusGlyph status={ticket.status} />
									<span class='min-w-0 flex-1 truncate'>{ticket.title}</span>
								</a>
							</li>
						)}
					</For>
				</ul>
			</Show>
		</section>
	)

	return (
		<div class='flex h-full flex-col'>
			<header
				data-tauri-drag-region
				class='border-line flex h-12 shrink-0 items-center justify-between border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
			>
				<div class='flex min-w-0 items-center gap-3'>
					<h1 class='text-fg text-[15px] font-medium'>{content.title.value}</h1>
					<Show when={root()}>
						{ticket => (
							<span class='flex min-w-0 items-center gap-2'>
								<span class='text-fg truncate text-[15px]'>{ticket().title}</span>
								<WayfinderChip kind='map' />
							</span>
						)}
					</Show>
				</div>
				<div class='flex items-center gap-2'>
					<Segmented.Root defaultValue='map'>
						<Segmented.List aria-label={content.views.value}>
							<Segmented.Trigger value='list' onClick={() => props.onView('list')}>
								{content.list.value}
							</Segmented.Trigger>
							<Segmented.Trigger value='board' onClick={() => props.onView('board')}>
								{content.board.value}
							</Segmented.Trigger>
							<Segmented.Trigger value='map'>{content.map.value}</Segmented.Trigger>
						</Segmented.List>
					</Segmented.Root>
					<Button tone='primary' onClick={() => props.onNew()}>
						<Icon svg={Plus} />
						{content.newTicket.value}
					</Button>
				</div>
			</header>
			<Show
				when={root()}
				fallback={
					<div class='flex flex-1 flex-col items-center justify-center gap-2 px-8 text-center'>
						<h2 class='text-fg text-[15px] font-medium'>{content.mapEmptyTitle.value}</h2>
						<p class='text-muted max-w-80 text-[13px] text-pretty'>{content.mapEmptyDetail.value}</p>
						<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>{content.mapEmptyHint.value}</code>
					</div>
				}
			>
				{ticket => (
					<div class='flex min-h-0 flex-1'>
						<div
							class='flex min-w-0 flex-1 flex-col items-center gap-6 overflow-auto p-8'
							onMouseLeave={() => setHovered(undefined)}
						>
							<Node
								project={props.project}
								ticket={ticket()}
								root
								dimmed={dimmed(ticket())}
								onHover={() => setHovered(ticket().id)}
							/>
							<Show
								when={children().length > 0}
								fallback={<p class='text-muted text-[13px]'>{content.noChildren.value}</p>}
							>
								<div class='flex w-full max-w-3xl flex-col items-center'>
									<span data-connector='stem' aria-hidden='true' class='bg-line h-6 w-px' />
									<span data-connector='bus' aria-hidden='true' class='bg-line h-px w-full' />
									<div class='grid w-full grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3'>
										<For each={children()}>
											{child => (
												<div class='flex flex-col items-center'>
													<span data-connector='stub' aria-hidden='true' class='bg-line h-4 w-px' />
													<Node
														project={props.project}
														ticket={child}
														dimmed={dimmed(child)}
														onHover={() => setHovered(child.id)}
													/>
												</div>
											)}
										</For>
									</div>
								</div>
							</Show>
							<p class='text-faint pt-4 font-mono text-[11px]'>
								{records.wayfinders.map.value} · {String(children().length)} children
							</p>
						</div>
						<aside
							class='border-line flex w-72 shrink-0 flex-col gap-3 overflow-y-auto border-l p-4'
							aria-label={content.frontier.value}
						>
							<h2 class='text-muted text-[11px]'>{content.frontier.value}</h2>
							<FrontierGroup title={content.takeable.value} tickets={takeable()} />
							<FrontierGroup title={content.blockedGroup.value} tickets={blocked()} />
							<FrontierGroup title={content.claimed.value} tickets={claimed()} />
							<FrontierGroup title={content.decisionsSoFar.value} tickets={decisions()} />
							<FrontierGroup title={content.outOfScope.value} tickets={out()} />
						</aside>
					</div>
				)}
			</Show>
		</div>
	)
}

export { MapView }
export type { TicketView }
