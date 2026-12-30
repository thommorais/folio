import type { Decision } from '@thom/desktop-core/domain/decision'
import { latestVerifyRun, type VerifyRun } from '@thom/desktop-core/domain/entry'
import type { TicketEvent } from '@thom/desktop-core/domain/event'
import type { Plan } from '@thom/desktop-core/domain/plan'
import { isTerminal, type Progress, type Ticket, ticketDescendants } from '@thom/desktop-core/domain/ticket'
import type { TicketsError } from '@thom/desktop-core/ports/tickets'
import { createMemo, createSignal, For, Match, onSettled, Show, Switch } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { cn } from 'tailwind-variants'
import { decisionPath, docPath, planPath, projectPath, ticketFullPath } from '_/app/route-paths'
import {
	CaretDown as ChevronDown,
	CaretRight as ChevronRight,
	CaretUp as ChevronUp,
	CornersOut as Focus,
	MapPin,
	ArrowsOutSimple as Maximize2,
	Sidebar as PanelRight,
} from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { modalOpen } from '_/components/ui/modal'
import { Markdown } from '_/components/markdown/markdown'
import { ProgressMeter } from '_/components/records/progress'
import { PriorityGlyph } from '_/components/records/priority'
import { StatusGlyph } from '_/components/records/status'
import { WayfinderChip } from '_/components/records/wayfinder'
import { Gone } from '_/components/states/gone'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Button } from '_/components/ui/button'
import { createHighlight } from '_/components/ui/highlight'
import { IconButton } from '_/components/ui/icon-button'
import { Keycap } from '_/components/ui/keycap'
import { Segmented } from '_/components/ui/segmented'
import { TagChip } from '_/components/ui/tag-chip'
import { ActivityFeed } from './activity-feed'
import { useFocusParam } from './focus-param'
import { AssigneeField, DueField } from './planning-fields'
import { MoreActions, PriorityMenu, StatusMenu, TitleEditor } from './ticket-controls'
import type { TicketChange, TicketDetail } from './ticket-detail.machine'

type RecordTab = 'overview' | 'activity' | 'children' | 'docs' | 'plans' | 'decisions'

type TicketDetailPaneProps = {
	readonly project: string
	readonly state: 'loading' | 'ready' | 'gone' | 'failed'
	readonly detail?: TicketDetail
	readonly ancestors: readonly Ticket[]
	readonly children: readonly Ticket[]
	readonly tickets: readonly Ticket[]
	readonly previous?: Ticket
	readonly next?: Ticket
	readonly focused: boolean
	readonly now: Date
	readonly onRetry: () => void
	readonly onNavigate: (ticket: Ticket) => void
	readonly onToggleFocus: () => void
	readonly onToggleRail: () => void
	readonly inPanel: boolean
	readonly saving: boolean
	readonly saveError?: TicketsError
	readonly plans: readonly Plan[]
	readonly decisions: readonly Decision[]
	readonly events: readonly TicketEvent[]
	readonly ticketSlug: string
	readonly onChange: (change: TicketChange) => void
}

const VerifyBadge = (props: { readonly run: VerifyRun }) => {
	const content = useIntlayer('tickets')
	const failed = () => props.run.failed > 0
	const label = () => {
		const count = failed() ? props.run.failed : props.run.passed
		if (count === 1) return failed() ? content.verifyFailedOne.value : content.verifyPassedOne.value
		const many = failed() ? content.verifyFailed : content.verifyPassed
		return many({ count: String(count) }).value
	}

	return (
		<TagChip class={cn('shrink-0', failed() ? 'text-red' : 'text-mint')} title={props.run.at.toLocaleString()}>
			{label()}
		</TagChip>
	)
}

const AncestryStrip = (
	props: Pick<
		TicketDetailPaneProps,
		| 'project'
		| 'ancestors'
		| 'children'
		| 'previous'
		| 'next'
		| 'focused'
		| 'onNavigate'
		| 'onToggleFocus'
		| 'onToggleRail'
		| 'inPanel'
		| 'saving'
		| 'ticketSlug'
	> & {
		readonly archived: boolean
		readonly verify: VerifyRun | undefined
		readonly onEditTitle: () => void
		readonly onArchive: (archived: boolean) => void
	},
) => {
	const content = useIntlayer('tickets')
	const { hrefOf } = useFocusParam()

	return (
		<div
			data-tauri-drag-region
			class={`border-line flex h-12 shrink-0 items-center gap-1.5 border-b pl-6 ${props.inPanel ? 'pr-11' : 'pr-3'}`}
		>
			<nav aria-label={content.ancestry.value} class='flex min-w-0 items-center gap-1.5'>
				<For each={props.ancestors}>
					{ancestor => (
						<a
							href={hrefOf(props.project, ancestor.slug)}
							title={ancestor.title}
							class='text-muted hover:text-fg flex min-w-0 items-center gap-1.5 text-[13px]'
						>
							<span class='truncate'>{ancestor.title}</span>
							<Icon svg={ChevronRight} class='text-faint size-3' />
						</a>
					)}
				</For>
			</nav>
			<span class='text-muted shrink-0 font-mono text-[11px]'>
				{content.depth({ depth: String(props.ancestors.length + 1) }).value}
			</span>
			<Show when={props.verify}>{run => <VerifyBadge run={run()} />}</Show>
			<span data-tauri-drag-region class='h-full flex-1' />
			<IconButton
				icon={ChevronUp}
				label={content.previousSibling.value}
				disabled={!props.previous}
				onClick={() => props.previous && props.onNavigate(props.previous)}
			/>
			<IconButton
				icon={ChevronDown}
				label={content.nextSibling.value}
				disabled={!props.next}
				onClick={() => props.next && props.onNavigate(props.next)}
			/>
			<IconButton
				icon={Focus}
				label={content.focusSubtree.value}
				aria-pressed={props.focused ? 'true' : 'false'}
				class='aria-pressed:text-fg aria-pressed:bg-dim'
				disabled={!props.focused && props.children.length === 0}
				onClick={() => props.onToggleFocus()}
			/>
			<a
				href={ticketFullPath(props.project, props.ticketSlug)}
				aria-label={content.fullPage.value}
				title={content.fullPage.value}
				class='text-muted hover:text-fg hover:bg-dim inline-flex size-7 shrink-0 items-center justify-center'
			>
				<Icon svg={Maximize2} class='size-[15px]' />
			</a>
			<MoreActions
				archived={props.archived}
				pending={props.saving}
				onEditTitle={() => props.onEditTitle()}
				onArchive={archived => props.onArchive(archived)}
			/>
			<IconButton
				icon={PanelRight}
				label={content.toggleRail.value}
				class='@min-[800px]:hidden [&_svg]:-scale-x-100'
				onClick={() => props.onToggleRail()}
			/>
		</div>
	)
}

const Properties = (props: {
	readonly ticket: Ticket
	readonly saving: boolean
	readonly onChange: (change: TicketChange) => void
}) => {
	const content = useIntlayer('tickets')
	const statusKey = () => `status:${props.ticket.status}`
	const priorityKey = () => `priority:${props.ticket.priority}`
	const assigneeKey = () => `assignee:${props.ticket.assignee}`
	const dueKey = () => `due:${props.ticket.dueDate?.getTime() ?? ''}`
	const changed = createHighlight(
		() => [statusKey(), priorityKey(), assigneeKey(), dueKey()],
		() => props.ticket.id,
	)
	const mark = (key: string) => (changed(key) ? 'change' : undefined)
	const [editingNote, setEditingNote] = createSignal(false)
	const [noteDraft, setNoteDraft] = createSignal('')
	const startNote = () => {
		setNoteDraft(props.ticket.note)
		setEditingNote(true)
	}
	const finishNote = (value: string, save: boolean) => {
		setEditingNote(false)
		if (!save) return
		const note = value.trim()
		if (note !== props.ticket.note) props.onChange({ kind: 'edit', edit: { note } })
	}
	onSettled(() => {
		const onKey = (event: KeyboardEvent) => {
			if (modalOpen() || event.key !== 'n' || event.metaKey || event.ctrlKey || event.altKey) return
			const target = event.target
			if (
				target instanceof HTMLElement &&
				(target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))
			) {
				return
			}
			event.preventDefault()
			startNote()
		}
		window.addEventListener('keydown', onKey)
		return () => window.removeEventListener('keydown', onKey)
	})
	return (
		<>
			<div class='flex flex-wrap items-center gap-2'>
				<span class='inline-flex' data-highlight={mark(statusKey())}>
					<StatusMenu
						status={props.ticket.status}
						pending={props.saving}
						onChange={status => props.onChange({ kind: 'status', status })}
					/>
				</span>
				<span class='inline-flex' data-highlight={mark(priorityKey())}>
					<PriorityMenu
						priority={props.ticket.priority}
						pending={props.saving}
						onChange={priority => props.onChange({ kind: 'edit', edit: { priority } })}
					/>
				</span>
				<Show when={props.ticket.wayfinder}>{kind => <WayfinderChip kind={kind()} />}</Show>
				<Show when={props.ticket.archived}>
					<TagChip>{content.archived.value}</TagChip>
				</Show>
			</div>
			<div class='flex flex-wrap items-center gap-2'>
				<For each={props.ticket.tags}>{tag => <TagChip>{tag}</TagChip>}</For>
				<span class='text-muted font-mono text-[11px]'>
					{content.size.value} {props.ticket.size ?? content.none.value}
				</span>
				<span class='inline-flex' data-highlight={mark(assigneeKey())}>
					<AssigneeField
						assignee={props.ticket.assignee}
						pending={props.saving}
						onChange={assignee => props.onChange({ kind: 'edit', edit: { assignee } })}
					/>
				</span>
				<span class='inline-flex' data-highlight={mark(dueKey())}>
					<DueField
						dueDate={props.ticket.dueDate}
						pending={props.saving}
						onChange={dueDate => props.onChange({ kind: 'edit', edit: { dueDate } })}
					/>
				</span>
			</div>
			<Show
				when={editingNote()}
				fallback={
					<button
						type='button'
						aria-label={content.statusNote.value}
						class='border-line flex items-center gap-2.5 rounded-md border px-3 py-2.5 text-left'
						onClick={startNote}
					>
						<Icon svg={MapPin} class='text-faint size-3.5' />
						<p class={`flex-1 text-[13px]/5 ${props.ticket.note ? 'text-fg' : 'text-muted'}`}>
							{props.ticket.note || content.noNote.value}
						</p>
						<Keycap>n</Keycap>
					</button>
				}
			>
				<div class='border-line focus-within:outline-blue flex items-center gap-2.5 rounded-md border px-3 py-2.5 focus-within:outline-2 focus-within:-outline-offset-1'>
					<Icon svg={MapPin} class='text-faint size-3.5' />
					<input
						ref={element => queueMicrotask(() => element.select())}
						aria-label={content.statusNote.value}
						maxlength={200}
						spellcheck={false}
						value={noteDraft()}
						class='text-fg focus-bare flex-1 bg-transparent text-[13px]/5'
						onInput={event => setNoteDraft(event.currentTarget.value)}
						onKeyDown={event => {
							if (event.key === 'Enter') {
								event.preventDefault()
								finishNote(event.currentTarget.value, true)
							}
							if (event.key === 'Escape') {
								event.preventDefault()
								finishNote(event.currentTarget.value, false)
							}
						}}
						onBlur={event => finishNote(event.currentTarget.value, true)}
					/>
				</div>
			</Show>
		</>
	)
}

const SubtreeList = (props: {
	readonly project: string
	readonly ticket: Ticket
	readonly tickets: readonly Ticket[]
	readonly focused: boolean
	readonly onToggleFocus: () => void
}) => {
	const content = useIntlayer('tickets')
	const { hrefOf } = useFocusParam()
	const rows = () => ticketDescendants(props.tickets, props.ticket.id)
	const subtreeProgress = (): Progress | undefined => {
		const counted = rows().filter(row => row.ticket.status !== 'cancelled')
		if (counted.length === 0) return undefined
		return { done: counted.filter(row => row.ticket.status === 'done').length, total: counted.length }
	}
	const childProgress = (ticket: Ticket): Progress | undefined => {
		const children = props.tickets.filter(child => child.parentId === ticket.id && child.status !== 'cancelled')
		if (children.length === 0) return undefined
		return { done: children.filter(child => child.status === 'done').length, total: children.length }
	}

	return (
		<>
			<div class='flex items-center gap-2 pb-2'>
				<h3 class='text-strong text-[13px] font-medium'>{content.wholeSubtree.value}</h3>
				<Show when={subtreeProgress()}>
					{progress => (
						<>
							<ProgressMeter progress={progress()} />
							<span class='text-muted font-mono text-[11px]'>
								{content.inSubtree({ count: String(progress().total) }).value}
							</span>
						</>
					)}
				</Show>
				<span class='flex-1' />
				<Button tone='outline' disabled={rows().length === 0} onClick={() => props.onToggleFocus()}>
					{props.focused ? content.focusedSubtree.value : content.focusSubtree.value}
				</Button>
			</div>
			<ul>
				<For each={rows()} fallback={<li class='text-muted text-[13px]'>{content.noChildren.value}</li>}>
					{row => (
						<li class='border-line border-b'>
							<a
								href={hrefOf(props.project, row.ticket.slug)}
								style={{ 'padding-left': `${row.depth * 15}px` }}
								class='hover:bg-dim/50 flex h-[34px] items-center gap-2 px-1'
							>
								<PriorityGlyph priority={row.ticket.priority} />
								<StatusGlyph status={row.ticket.status} />
								<span class={`truncate text-[13px] ${isTerminal(row.ticket.status) ? 'text-muted' : 'text-fg'}`}>
									{row.ticket.title}
								</span>
								<Show when={childProgress(row.ticket)}>
									{progress => (
										<span class='ms-auto'>
											<ProgressMeter progress={progress()} />
										</span>
									)}
								</Show>
							</a>
						</li>
					)}
				</For>
			</ul>
		</>
	)
}

const TicketBody = (props: {
	readonly ticket: Ticket
	readonly entries: TicketDetail['entries']
	readonly project: string
	readonly children: readonly Ticket[]
	readonly now: Date
	readonly saving: boolean
	readonly saveError?: TicketsError
	readonly editingTitle: boolean
	readonly plans: readonly Plan[]
	readonly decisions: readonly Decision[]
	readonly events: readonly TicketEvent[]
	readonly tickets: readonly Ticket[]
	readonly focused: boolean
	readonly onToggleFocus: () => void
	readonly onEditTitle: (editing: boolean) => void
	readonly onChange: (change: TicketChange) => void
}) => {
	const content = useIntlayer('tickets')
	const slug = createMemo(() => props.ticket.slug)
	const docs = () => props.entries.filter(entry => entry.kind === 'doc')
	const [tab, setTab] = createSignal((): RecordTab => {
		slug()
		return 'overview'
	})

	return (
		<div class='flex flex-col gap-4 px-8 py-6 @max-[560px]:px-5'>
			<Show
				when={props.editingTitle}
				fallback={<h2 class='text-strong text-[22px]/7 font-semibold select-text'>{props.ticket.title}</h2>}
			>
				<TitleEditor
					title={props.ticket.title}
					onSave={title => {
						props.onEditTitle(false)
						props.onChange({ kind: 'edit', edit: { title } })
					}}
					onCancel={() => props.onEditTitle(false)}
				/>
			</Show>
			<Show when={props.saveError}>
				{error => (
					<p role='alert' class='text-red text-xs'>
						{content.saveErrors[error()].value}
					</p>
				)}
			</Show>
			<Properties ticket={props.ticket} saving={props.saving} onChange={props.onChange} />
			<Segmented.Root defaultValue='overview' value={tab()} onValueChange={value => setTab(value as RecordTab)}>
				<Segmented.List aria-label={content.recordTabs.value} class='w-full flex-wrap justify-start'>
					<Segmented.Trigger value='overview'>{content.overview.value}</Segmented.Trigger>
					<Segmented.Trigger value='activity'>
						{content.activity.value}
						<Show when={props.entries.length > 0}> {props.entries.length}</Show>
					</Segmented.Trigger>
					<Segmented.Trigger value='children'>
						{content.children.value}
						<Show when={props.children.length > 0}> {props.children.length}</Show>
					</Segmented.Trigger>
					<Segmented.Trigger value='docs'>
						{content.docs.value}
						<Show when={docs().length > 0}> {docs().length}</Show>
					</Segmented.Trigger>
					<Segmented.Trigger value='plans'>
						{content.plans.value}
						<Show when={props.plans.length > 0}> {props.plans.length}</Show>
					</Segmented.Trigger>
					<Segmented.Trigger value='decisions'>
						{content.decisions.value}
						<Show when={props.decisions.length > 0}> {props.decisions.length}</Show>
					</Segmented.Trigger>
				</Segmented.List>
			</Segmented.Root>
			<Switch>
				<Match when={tab() === 'overview'}>
					<Show when={props.ticket.body} fallback={<p class='text-muted text-sm'>{content.noBody.value}</p>}>
						{body => <Markdown source={body()} />}
					</Show>
					<div>
						<div class='flex items-center gap-2 pt-3'>
							<h3 class='text-strong text-[13px] font-medium'>{content.activity.value}</h3>
							<span class='text-muted font-mono text-[11px]'>{content.activityHint.value}</span>
						</div>
						<ActivityFeed entries={props.entries} now={props.now} />
					</div>
				</Match>
				<Match when={tab() === 'activity'}>
					<ActivityFeed entries={props.entries} now={props.now} />
					<section class='pt-6' aria-labelledby='ticket-history'>
						<div class='flex items-baseline gap-2 pb-2'>
							<h3 id='ticket-history' class='text-strong text-[13px] font-medium'>
								{content.history.value}
							</h3>
							<span class='text-muted font-mono text-[11px]'>{String(props.events.length)}</span>
						</div>
						<ul>
							<For each={props.events} fallback={<li class='text-muted text-[13px]'>{content.noHistory.value}</li>}>
								{event => (
									<li class='border-line flex items-center gap-3 border-b py-2 text-[12px]'>
										<time class='text-faint w-12 shrink-0 font-mono text-[11px]' datetime={event.at.toISOString()}>
											{new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' }).format(event.at)}
										</time>
										<span class='text-fg w-20 shrink-0 font-mono text-[11px]'>{event.kind}</span>
										<Show when={event.from || event.to}>
											<span class='text-muted font-mono text-[11px]'>
												{event.from || '—'} → {event.to || '—'}
											</span>
										</Show>
										<span class='text-faint ms-auto font-mono text-[11px]'>{event.source}</span>
									</li>
								)}
							</For>
						</ul>
					</section>
				</Match>
				<Match when={tab() === 'children'}>
					<SubtreeList
						project={props.project}
						ticket={props.ticket}
						tickets={props.tickets}
						focused={props.focused}
						onToggleFocus={props.onToggleFocus}
					/>
				</Match>
				<Match when={tab() === 'docs'}>
					<ul>
						<For each={docs()} fallback={<li class='text-muted text-[13px]'>{content.noDocs.value}</li>}>
							{doc => (
								<li class='border-line border-b'>
									<a
										href={docPath(props.project, doc.slug)}
										class='hover:bg-dim/50 flex h-[34px] items-center gap-2 px-1'
									>
										<span class='text-fg truncate text-[13px]'>{doc.title}</span>
										<span class='text-faint ms-auto font-mono text-[11px]'>{doc.slug}</span>
									</a>
								</li>
							)}
						</For>
					</ul>
				</Match>
				<Match when={tab() === 'plans'}>
					<ul>
						<For each={props.plans} fallback={<li class='text-muted text-[13px]'>{content.noPlans.value}</li>}>
							{plan => (
								<li class='border-line border-b'>
									<a
										href={planPath(props.project, plan.slug)}
										class='hover:bg-dim/50 flex h-[34px] items-center gap-2 px-1'
									>
										<span class='text-fg truncate text-[13px]'>{plan.title}</span>
										<span class='text-muted ms-auto font-mono text-[11px]'>{plan.status}</span>
									</a>
								</li>
							)}
						</For>
					</ul>
				</Match>
				<Match when={tab() === 'decisions'}>
					<ul>
						<For each={props.decisions} fallback={<li class='text-muted text-[13px]'>{content.noDecisions.value}</li>}>
							{decision => (
								<li class='border-line border-b'>
									<a
										href={decisionPath(props.project, decision.number)}
										class='hover:bg-dim/50 flex h-[34px] items-center gap-2 px-1'
									>
										<span class='text-muted shrink-0 font-mono text-[11px]'>{decision.reference}</span>
										<span class='text-fg truncate text-[13px]'>{decision.title}</span>
									</a>
								</li>
							)}
						</For>
					</ul>
				</Match>
			</Switch>
		</div>
	)
}

const TicketDetailPane = (props: TicketDetailPaneProps) => {
	const content = useIntlayer('tickets')
	const slug = createMemo(() => props.detail?.ticket.slug)
	const [editingTitle, setEditingTitle] = createSignal((): boolean => {
		slug()
		return false
	})

	return (
		<section class='flex h-full min-w-0 flex-1 flex-col' aria-label={props.detail?.ticket.title}>
			<Switch>
				<Match when={props.state === 'gone'}>
					<div data-tauri-drag-region class='h-12 shrink-0' />
					<Gone
						title={content.goneTitle.value}
						detail={content.goneDetail.value}
						backLabel={content.backToTickets.value}
						backHref={projectPath(props.project, 'tickets')}
					/>
				</Match>
				<Match when={props.state === 'failed'}>
					<div data-tauri-drag-region class='h-12 shrink-0' />
					<LoadError class='m-6' message={content.detailFailed.value} onRetry={() => props.onRetry()} />
				</Match>
				<Match when={props.detail}>
					{detail => (
						<>
							<AncestryStrip
								project={props.project}
								ancestors={props.ancestors}
								children={props.children}
								previous={props.previous}
								next={props.next}
								focused={props.focused}
								onNavigate={props.onNavigate}
								onToggleFocus={props.onToggleFocus}
								onToggleRail={props.onToggleRail}
								inPanel={props.inPanel}
								saving={props.saving}
								ticketSlug={detail().ticket.slug}
								archived={detail().ticket.archived}
								verify={latestVerifyRun(detail().entries)}
								onEditTitle={() => setEditingTitle(true)}
								onArchive={archived => props.onChange({ kind: 'edit', edit: { archived } })}
							/>
							<div class='min-h-0 flex-1 overflow-y-auto' aria-busy={props.state === 'loading' ? 'true' : 'false'}>
								<TicketBody
									ticket={detail().ticket}
									entries={detail().entries}
									project={props.project}
									children={props.children}
									now={props.now}
									saving={props.saving}
									saveError={props.saveError}
									plans={props.plans}
									decisions={props.decisions}
									events={props.events}
									tickets={props.tickets}
									focused={props.focused}
									onToggleFocus={props.onToggleFocus}
									editingTitle={editingTitle()}
									onEditTitle={setEditingTitle}
									onChange={props.onChange}
								/>
							</div>
						</>
					)}
				</Match>
				<Match when={props.state === 'loading'}>
					<div data-tauri-drag-region class='border-line h-12 shrink-0 border-b' />
					<RowSkeleton class='px-5 pt-4' rows={4} />
				</Match>
			</Switch>
		</section>
	)
}

const NoSelection = () => {
	const content = useIntlayer('tickets')

	return (
		<section class='flex h-full min-w-0 flex-1 flex-col'>
			<div data-tauri-drag-region class='h-12 shrink-0' />
			<p class='text-muted m-auto text-[13px]'>{content.noSelection.value}</p>
		</section>
	)
}

export { NoSelection, TicketDetailPane }
