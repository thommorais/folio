import {
	buildTicketTree,
	relationEdits,
	type Ticket,
	ticketAncestry,
	ticketSiblings,
} from '@thom/desktop-core/domain/ticket'
import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { err, ok } from '@thom/safe-return'
import { useLocation, useNavigate, useParams, useSearchParams } from '@solidjs/router'
import { useShell } from '_/components/shell/shell-context'
import { createEffect, createMemo, createSignal, onSettled, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { fromPromise } from 'xstate'
import { useActor, useSelector } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'
import { useDataRefresh } from '_/app/refresh'
import { projectPath, ticketPath } from '_/app/route-paths'
import { createHighlight } from '_/components/ui/highlight'
import { modalOpen } from '_/components/ui/modal'
import { useNotify } from '_/components/ui/notice'
import { BoardPanel } from './board-panel'
import { BoardView } from './board'
import { MapView } from './map'
import { ContextRail } from './context-rail'
import { NoSelection, TicketDetailPane } from './ticket-detail'
import { type DetailInput, type SaveInput, type TicketDetail, ticketDetailMachine } from './ticket-detail.machine'
import type { Relate } from './relations'
import { useFocusParam } from './focus-param'
import { focusContains, type LoadInput, shownRows, ticketsMachine } from './tickets.machine'
import { TicketsHeader, type TicketView } from './tickets-header'
import { NewTicketDialog } from './new-ticket-dialog'
import { type TicketFilter, TreePane } from './tree-pane'

type TicketsParams = {
	readonly project: string
	readonly ticket?: string
}

const isTyping = (target: EventTarget | null): boolean =>
	target instanceof HTMLElement &&
	(target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))

const isTab = (target: EventTarget | null): boolean =>
	target instanceof HTMLElement && target.closest('[role="tablist"]') !== null

const parentIds = (tickets: readonly Ticket[]): ReadonlySet<string> => {
	const ids = new Set(tickets.map(ticket => ticket.id))
	return new Set(tickets.flatMap(ticket => (ticket.parentId && ids.has(ticket.parentId) ? [ticket.parentId] : [])))
}

const SelectedTicket = (props: {
	readonly project: string
	readonly slug: string
	readonly tickets: readonly Ticket[]
	readonly focus?: string
	readonly replaced?: Ticket
	readonly inPanel: boolean
	readonly onChanged: (ticket: Ticket) => void
	readonly onNavigate: (ticket: Ticket) => void
	readonly onFocus: (slug: string | undefined) => void
	readonly onSaved: (ticket: Ticket) => void
}) => {
	const { clock, decisions, entries, events, interviews: interviewsPort, plans: plansPort, tickets } = useContainer()
	const [railOpen, setRailOpen] = createSignal(false)
	const content = useIntlayer('tickets')
	const notify = useNotify()
	const [snapshot, send] = useActor(
		ticketDetailMachine.provide({
			actors: {
				load: fromPromise(async ({ input }: { input: DetailInput }) => {
					const [ticket, records, planList, decisionList, history, interviews] = await Promise.all([
						tickets.get(input.project, input.ticket),
						entries.forTicket(input.project, input.ticket),
						plansPort.list(input.project),
						decisions.list(input.project, {}),
						events.forTicket(input.project, input.ticket),
						interviewsPort.list(input.project),
					])
					if (!ticket.success) return ticket
					if (
						!records.success ||
						!planList.success ||
						!decisionList.success ||
						!history.success ||
						!interviews.success
					) {
						return err(TicketsError.Unavailable)
					}
					return ok<TicketDetail>({
						ticket: ticket.data,
						entries: records.data,
						plans: planList.data.filter(plan => plan.ticketId === ticket.data.id),
						decisions: decisionList.data.filter(decision => decision.ticketId === ticket.data.id),
						events: history.data,
						interviews: interviews.data.filter(interview => interview.ticketId === ticket.data.id),
					})
				}),
				save: fromPromise(({ input }: { input: SaveInput }) =>
					input.change.kind === 'status'
						? tickets.setStatus(input.project, input.ticket, input.change.status)
						: tickets.edit(input.project, input.ticket, input.change.edit),
				),
			},
			actions: {
				saved: ({ event }) => {
					const output = (event as { output?: { success: boolean; data?: Ticket } }).output
					if (output?.success && output.data) props.onSaved(output.data)
				},
			},
		}),
	)

	createEffect(
		() => [props.project, props.slug] as const,
		([project, ticket]) => {
			send({ type: 'SELECT', project, ticket })
			setRailOpen(false)
		},
	)

	useDataRefresh(() => send({ type: 'REFRESH' }))

	createEffect(
		() => props.replaced,
		replaced => {
			if (replaced !== undefined) send({ type: 'REPLACE', ticket: replaced })
		},
	)

	const state = () => {
		const current = snapshot()
		if (current.matches('gone')) return 'gone'
		if (current.matches('failed')) return 'failed'
		if (current.matches('loading') || current.matches('idle')) return 'loading'
		if (current.matches('saving')) return 'ready'
		return 'ready'
	}
	const ticket = () => snapshot().context.data?.ticket
	const relate = async (
		source: Ticket,
		...[kind, other, linked]: Parameters<Relate>
	): Promise<TicketsError | undefined> => {
		const project = props.project
		for (const change of relationEdits(source, other, kind, linked)) {
			const result = await tickets.edit(project, change.ticket, change.edit)
			if (!result.success) return result.error
			props.onChanged(result.data)
			send({ type: 'REPLACE', ticket: result.data })
		}
		if (!linked) notify({ text: content.relationRemoved.value })
		return undefined
	}
	const siblings = () => {
		const current = ticket()
		return current ? ticketSiblings(props.tickets, current.id) : []
	}
	const siblingAt = (offset: number) => {
		const current = ticket()
		const list = siblings()
		const index = list.findIndex(item => item.id === current?.id)
		return index < 0 ? undefined : list[index + offset]
	}

	return (
		<div class='@container relative flex h-full min-w-0 flex-1'>
			<TicketDetailPane
				project={props.project}
				ticketSlug={props.slug}
				state={state()}
				detail={snapshot().context.data}
				ancestors={ticket() ? ticketAncestry(props.tickets, ticket()!.id) : []}
				children={props.tickets.filter(item => item.parentId !== undefined && item.parentId === ticket()?.id)}
				tickets={props.tickets}
				previous={siblingAt(-1)}
				next={siblingAt(1)}
				focused={ticket() !== undefined && ticket()?.slug === props.focus}
				now={clock.now()}
				onRetry={() => send({ type: 'RETRY' })}
				onNavigate={props.onNavigate}
				onToggleFocus={() => {
					const current = ticket()
					if (current) props.onFocus(current.slug === props.focus ? undefined : current.slug)
				}}
				onToggleRail={() => setRailOpen(open => !open)}
				inPanel={props.inPanel}
				saving={snapshot().matches('saving')}
				saveError={snapshot().context.saveError}
				plans={snapshot().context.data?.plans ?? []}
				decisions={snapshot().context.data?.decisions ?? []}
				events={snapshot().context.data?.events ?? []}
				onChange={change => send({ type: 'CHANGE', change })}
			/>
			<Show when={state() === 'ready' ? ticket() : undefined}>
				{current => (
					<div
						class={cn(
							'flex h-full shrink-0',
							railOpen()
								? 'absolute top-12 right-0 bottom-0 z-10 shadow-[-8px_0_24px_-12px_rgb(0_0_0/0.25)]'
								: '@max-[800px]:hidden',
							railOpen() && '@min-[800px]:static @min-[800px]:shadow-none',
						)}
					>
						<ContextRail
							project={props.project}
							ticket={current()}
							parent={props.tickets.find(item => item.id === current().parentId)}
							siblings={siblings()}
							tickets={props.tickets}
							onRelate={(kind, other, linked) => relate(current(), kind, other, linked)}
							interviews={snapshot().context.data?.interviews ?? []}
							onResolve={async (answer, detail) => {
								const saved = await tickets.resolve(props.project, current().slug, answer, detail)
								if (!saved.success) return saved.error
								send({ type: 'REPLACE', ticket: saved.data })
								props.onSaved(saved.data)
								return undefined
							}}
						/>
					</div>
				)}
			</Show>
		</div>
	)
}

const TicketsPage = () => {
	const params = useParams<TicketsParams>()
	const [, setSearch] = useSearchParams()
	const location = useLocation()
	const navigate = useNavigate()
	const { focus: focusParam, setFocus, hrefOf } = useFocusParam()
	const { tickets } = useContainer()
	const [creating, setCreating] = createSignal(false)
	const [parent, setParent] = createSignal<Ticket>()
	const [boardError, setBoardError] = createSignal(false)
	const [replaced, setReplaced] = createSignal<Ticket>()
	const content = useIntlayer('tickets')
	const notices = useIntlayer('notice')
	const notify = useNotify()
	const shell = useShell()
	let mounted = true
	onSettled(() => () => {
		mounted = false
	})
	const [snapshot, send, actor] = useActor(
		ticketsMachine.provide({
			actors: {
				load: fromPromise(({ input }: { input: LoadInput }) =>
					tickets.list(input.project, { includeArchived: input.includeArchived }),
				),
			},
		}),
	)

	useDataRefresh(() => send({ type: 'REFRESH' }))

	const ticketList = useSelector(actor, state => state.context.tickets)
	const expanded = useSelector(actor, state => state.context.expanded)
	const focusedSlug = useSelector(actor, state => state.context.focus)
	const loaded = createMemo(() => ticketList() ?? [])
	const arrived = createHighlight(() =>
		ticketList()
			?.filter(ticket => !ticket.archived)
			.map(ticket => ticket.id),
	)
	const [filter, setFilter] = createSignal<TicketFilter>({ statuses: [], text: '' })
	const filtered = createMemo(() => {
		const active = filter()
		const list = loaded()
		const needle = active.text.trim().toLowerCase()
		if (active.statuses.length === 0 && needle === '') return list
		const matches = (ticket: Ticket) =>
			(active.statuses.length === 0 || active.statuses.includes(ticket.status)) &&
			(needle === '' || `${ticket.title} ${ticket.tags.join(' ')} ${ticket.note}`.toLowerCase().includes(needle))
		const ids = new Set<string>()
		for (const ticket of list.filter(matches)) {
			ids.add(ticket.id)
			for (const ancestor of ticketAncestry(list, ticket.id)) ids.add(ancestor.id)
		}
		return list.filter(ticket => ids.has(ticket.id))
	})
	const tree = createMemo(() => buildTicketTree(filtered()))
	const rows = createMemo(() => shownRows({ tickets: filtered(), expanded: expanded(), focus: focusedSlug() }, tree()))
	const parents = createMemo(() => [...parentIds(filtered())])
	const allExpanded = createMemo(() => parents().length > 0 && parents().every(id => expanded().has(id)))

	createEffect(
		() => params.ticket,
		slug => {
			if (slug) send({ type: 'REVEAL', slug })
		},
	)

	createEffect(
		() => params.project,
		project => send({ type: 'SET_PROJECT', project }),
	)

	createEffect(
		() => focusParam(),
		slug => send(slug === undefined ? { type: 'UNFOCUS' } : { type: 'FOCUS', slug }),
	)

	createEffect(
		() => {
			const list = ticketList()
			const focused = focusParam()
			return list !== undefined && focused !== undefined && params.ticket !== undefined
				? !focusContains(list, focused, params.ticket)
				: false
		},
		outside => {
			if (outside) setFocus(undefined, { replace: true })
		},
	)

	const view = (): TicketView => {
		const requested = new URLSearchParams(location.search).get('view')
		return requested === 'board' || requested === 'map' ? requested : 'list'
	}
	const boardPath = () => `${projectPath(params.project, 'tickets')}?view=board`
	const listPath = () => (view() === 'board' ? boardPath() : projectPath(params.project, 'tickets'))
	let listed: string | undefined
	createEffect(
		() => params.project,
		() => {
			listed = undefined
		},
	)
	const setView = (next: TicketView) => {
		if (next === 'board') {
			listed = params.ticket
			navigate(boardPath())
			return
		}
		if (next === 'list' && view() === 'board' && params.ticket === undefined && listed !== undefined) {
			navigate(ticketPath(params.project, listed))
			return
		}
		setSearch({ view: next === 'list' ? undefined : next })
	}
	const open = (ticket: Ticket) => navigate(hrefOf(params.project, ticket.slug))
	const focusInList = (slug: string | undefined) =>
		navigate(ticketPath(params.project, params.ticket ?? slug ?? '', slug))
	const focusedTicket = () => loaded().find(ticket => ticket.slug === (focusedSlug() ?? params.ticket))
	const startCreate = () => {
		setParent(focusedTicket())
		setCreating(true)
	}
	const moveTicket = async (ticket: Ticket, status: Parameters<typeof tickets.setStatus>[2]) => {
		const result = await tickets.setStatus(params.project, ticket.slug, status)
		if (!result.success) {
			setBoardError(true)
			return
		}
		setBoardError(false)
		send({ type: 'UPDATE', ticket: result.data })
		setReplaced(result.data)
	}
	const unarchive = async (project: string, ticket: Ticket) => {
		const result = await tickets.edit(project, ticket.slug, { archived: false })
		if (!result.success) {
			notify({ text: notices.undoFailed.value, undo: () => void unarchive(project, ticket) })
			return
		}
		if (mounted && params.project === project) {
			send({ type: 'UPDATE', ticket: result.data })
			setReplaced(result.data)
		}
		navigate(
			mounted && params.project === project ? hrefOf(project, result.data.slug) : ticketPath(project, result.data.slug),
		)
	}
	const saved = (ticket: Ticket) => {
		const before = loaded().find(item => item.id === ticket.id)
		const project = params.project
		send({ type: 'UPDATE', ticket })
		if (!ticket.archived) return
		if (before?.archived === false)
			notify({
				text: content.archivedNotice({ title: ticket.title }).value,
				undo: () => void unarchive(project, ticket),
			})
		if (!snapshot().context.includeArchived) navigate(listPath())
	}
	const focus = (slug: string | undefined) => setFocus(slug)
	const focusTrail = () => {
		const slug = focusedSlug()
		const focused = loaded().find(item => item.slug === slug)
		return focused ? { ticket: focused, ancestors: ticketAncestry(loaded(), focused.id) } : undefined
	}

	const selectedTicket = (slug: () => string, inPanel: boolean) => (
		<SelectedTicket
			project={params.project}
			slug={slug()}
			inPanel={inPanel}
			tickets={loaded()}
			focus={focusedSlug()}
			onNavigate={open}
			onFocus={inPanel ? focusInList : focus}
			replaced={replaced()}
			onSaved={saved}
			onChanged={ticket => send({ type: 'UPDATE', ticket })}
		/>
	)

	onSettled(() => {
		const onKey = (event: KeyboardEvent) => {
			if (
				view() !== 'list' ||
				modalOpen() ||
				isTyping(event.target) ||
				isTab(event.target) ||
				event.metaKey ||
				event.ctrlKey ||
				event.altKey
			)
				return
			if (!['j', 'k', 'ArrowRight', 'ArrowLeft'].includes(event.key)) return
			const list = rows()
			const index = list.findIndex(row => row.ticket.slug === params.ticket)
			const row = list[index]
			if (event.key === 'j' || event.key === 'k') {
				const target = list[index < 0 ? 0 : index + (event.key === 'j' ? 1 : -1)]
				if (!target) return
				event.preventDefault()
				open(target.ticket)
				return
			}
			if (!row) return
			if (event.key === 'ArrowRight' && row.hasChildren && !row.expanded) {
				event.preventDefault()
				send({ type: 'EXPAND', id: row.ticket.id })
			}
			if (event.key === 'ArrowLeft') {
				event.preventDefault()
				if (row.expanded) send({ type: 'COLLAPSE', id: row.ticket.id })
				else {
					const parent = loaded().find(item => item.id === row.ticket.parentId)
					if (parent) open(parent)
				}
			}
		}
		window.addEventListener('keydown', onKey)
		return () => window.removeEventListener('keydown', onKey)
	})

	return (
		<div class='flex h-full flex-col'>
			<TicketsHeader view={view()} onView={setView} onNew={startCreate} />
			<div class='flex min-h-0 flex-1'>
				{view() === 'board' ? (
					<div class='relative flex min-w-0 flex-1 overflow-hidden'>
						<BoardView
							project={params.project}
							tickets={loaded()}
							loading={snapshot().matches('loading')}
							selected={params.ticket}
							onMove={(ticket, status) => void moveTicket(ticket, status)}
							error={boardError()}
						/>
						<Show when={params.ticket}>
							{slug => (
								<BoardPanel slug={slug()} onClose={() => navigate(listPath())}>
									{selectedTicket(slug, true)}
								</BoardPanel>
							)}
						</Show>
					</div>
				) : view() === 'map' ? (
					<MapView
						project={params.project}
						tickets={loaded()}
						root={loaded().find(ticket => ticket.slug === params.ticket && ticket.wayfinder === 'map')}
					/>
				) : (
					<>
						<TreePane
							project={params.project}
							rows={rows()}
							arrived={arrived}
							selected={params.ticket}
							loading={snapshot().matches('loading') || snapshot().matches('idle')}
							failed={snapshot().matches('failed')}
							includeArchived={snapshot().context.includeArchived}
							allExpanded={allExpanded()}
							focusTrail={focusTrail()}
							onFocus={focus}
							onToggle={id => send({ type: 'TOGGLE', id })}
							onToggleAll={() => send({ type: allExpanded() ? 'COLLAPSE_ALL' : 'EXPAND_ALL' })}
							onArchived={shown => send({ type: 'SET_ARCHIVED', shown })}
							onRetry={() => send({ type: 'RETRY' })}
							filter={filter()}
							onFilter={setFilter}
						/>
						<Show when={params.ticket} fallback={<NoSelection />}>
							{slug => selectedTicket(slug, false)}
						</Show>
					</>
				)}
			</div>
			<NewTicketDialog
				open={creating()}
				onOpenChange={open => {
					setCreating(open)
					if (!open) setParent(undefined)
				}}
				projectName={shell.projects().find(project => project.slug === params.project)?.name ?? params.project}
				parent={parent()}
				onClearParent={() => setParent(undefined)}
				onCreate={async draft => {
					const created = await tickets.create(params.project, draft)
					if (!created.success) return created.error
					send({ type: 'UPDATE', ticket: created.data })
					setCreating(false)
					navigate(hrefOf(params.project, created.data.slug))
					return undefined
				}}
			/>
		</div>
	)
}

export { TicketsPage }
