import type { TicketRow } from '@thom/desktop-core/domain/ticket'
import { ChevronDown, ChevronRight, ChevronsUpDown, ListFilter, Plus } from 'lucide-static'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { PriorityGlyph } from '_/components/records/priority'
import { ProgressMeter } from '_/components/records/progress'
import { StatusGlyph } from '_/components/records/status'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Button } from '_/components/ui/button'
import { FilterChip } from '_/components/ui/filter-chip'
import { Hint } from '_/components/ui/keycap'
import { createPanelWidth, ResizeHandle } from '_/components/ui/resizer'
import { Segmented } from '_/components/ui/segmented'

const TREE_PANEL = { key: 'tree', min: 240, max: 560 } as const

type TreePaneProps = {
	readonly project: string
	readonly rows: readonly TicketRow[]
	readonly selected?: string
	readonly loading: boolean
	readonly failed: boolean
	readonly includeArchived: boolean
	readonly allExpanded: boolean
	readonly onToggle: (id: string) => void
	readonly onToggleAll: () => void
	readonly onArchived: (shown: boolean) => void
	readonly onRetry: () => void
}

const TreeRow = (props: { readonly row: TicketRow; readonly project: string; readonly selected: boolean; readonly onToggle: () => void }) => {
	const content = useIntlayer('tickets')
	const terminal = () => props.row.ticket.status === 'cancelled'

	return (
		<li
			role='treeitem'
			aria-level={props.row.depth + 1}
			aria-expanded={props.row.hasChildren ? (props.row.expanded ? 'true' : 'false') : undefined}
			aria-selected={props.selected ? 'true' : 'false'}
			class={cn('border-line flex h-[34px] items-center gap-2 border-b pr-3 pl-3', props.selected && 'bg-dim')}
		>
			<span class='shrink-0' style={{ width: `${props.row.depth * 16}px` }} />
			<button
				type='button'
				tabindex={-1}
				aria-label={`${props.row.expanded ? content.collapse.value : content.expand.value}: ${props.row.ticket.title}`}
				class={cn('text-muted hover:text-fg flex size-3.5 shrink-0', !props.row.hasChildren && 'invisible')}
				onClick={() => props.onToggle()}
			>
				<Icon svg={props.row.expanded ? ChevronDown : ChevronRight} class='size-3.5' />
			</button>
			<PriorityGlyph priority={props.row.ticket.priority} />
			<StatusGlyph status={props.row.ticket.status} />
			<a
				href={ticketPath(props.project, props.row.ticket.slug)}
				tabindex={props.selected ? 0 : -1}
				class={cn(
					'flex min-w-0 flex-1 items-center gap-2 text-[13px] outline-none',
					terminal() ? 'text-muted' : 'text-fg',
				)}
			>
				<span class='truncate'>{props.row.ticket.title}</span>
				<Show when={props.row.ticket.note}>
					<span class='text-muted truncate text-xs'>{props.row.ticket.note}</span>
				</Show>
			</a>
			<Show when={props.row.progress}>
				{progress => (
					<span class='max-xl:hidden'>
						<ProgressMeter progress={progress()} />
					</span>
				)}
			</Show>
		</li>
	)
}

const TreePane = (props: TreePaneProps) => {
	const content = useIntlayer('tickets')
	const panel = createPanelWidth(TREE_PANEL)

	return (
		<section
			class='border-line relative flex h-full w-80 shrink-0 flex-col border-r xl:w-96'
			aria-labelledby='tickets-title'
			style={panel.style()}
		>
			<header data-tauri-drag-region class='border-line flex h-12 shrink-0 items-center justify-between border-b pr-3 pl-4'>
				<h1 id='tickets-title' class='text-fg text-[15px] font-medium'>
					{content.title.value}
				</h1>
				<Segmented.Root defaultValue='list'>
					<Segmented.List aria-label={content.views.value}>
						<Segmented.Trigger value='list'>{content.list.value}</Segmented.Trigger>
						<Segmented.Trigger value='board' disabled title={content.viewSoon.value}>
							{content.board.value}
						</Segmented.Trigger>
						<Segmented.Trigger value='map' disabled title={content.viewSoon.value}>
							{content.map.value}
						</Segmented.Trigger>
					</Segmented.List>
				</Segmented.Root>
				<Button tone='primary' disabled title={content.viewSoon.value}>
					<Icon svg={Plus} />
					{content.newTicket.value}
				</Button>
			</header>
			<div class='border-line flex shrink-0 items-center gap-1.5 border-b py-2 pr-3 pl-4'>
				<FilterChip
					name={content.archived.value}
					value={props.includeArchived ? content.shown.value : content.hidden.value}
					removeLabel={props.includeArchived ? content.hideArchived.value : content.showArchived.value}
					onRemove={() => props.onArchived(!props.includeArchived)}
				/>
				<Button tone='ghost' disabled title={content.viewSoon.value}>
					<Icon svg={ListFilter} />
					{content.filter.value}
				</Button>
				<span class='flex-1' />
				<Button
					tone='ghost'
					aria-label={props.allExpanded ? content.collapseAll.value : content.expandAll.value}
					class='whitespace-nowrap'
					onClick={() => props.onToggleAll()}
				>
					<Icon svg={ChevronsUpDown} />
					<span class='max-xl:hidden'>
						{props.allExpanded ? content.collapseAll.value : content.expandAll.value}
					</span>
					<span class='xl:hidden'>{content.all.value}</span>
				</Button>
			</div>
			<div class='min-h-0 flex-1 overflow-y-auto'>
				<Show when={props.failed}>
					<LoadError class='m-3' message={content.loadFailed.value} onRetry={() => props.onRetry()} />
				</Show>
				<Show when={props.loading}>
					<RowSkeleton />
				</Show>
				<Show when={!props.loading && !props.failed}>
					<ul role='tree' aria-label={content.tree.value}>
						<For
							each={props.rows}
							keyed={row => row.ticket.id}
							fallback={<li class='text-muted px-4 py-3 text-[13px]'>{content.empty.value}</li>}
						>
							{row => (
								<TreeRow
									row={row()}
									project={props.project}
									selected={row().ticket.slug === props.selected}
									onToggle={() => props.onToggle(row().ticket.id)}
								/>
							)}
						</For>
					</ul>
				</Show>
			</div>
			<footer class='border-line flex shrink-0 items-center gap-3 border-t px-4 py-2'>
				<Hint keys='j k' label={content.hints.move.value} />
				<Hint keys='← →' label={content.hints.fold.value} />
			</footer>
			<ResizeHandle edge='right' label={content.resizeTree.value} panel={panel} />
		</section>
	)
}

export { TreePane }
