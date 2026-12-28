import { formatAge, relativeDay } from '@thom/desktop-core/domain/age'
import { entryHeadline } from '@thom/desktop-core/domain/entry'
import { isOpenPlan, type Plan } from '@thom/desktop-core/domain/plan'
import { type Progress, type Ticket, isDecisionTicket, isTerminal } from '@thom/desktop-core/domain/ticket'
import { useParams } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { createEffect, createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { decisionPath, docPath, homePath, planPath, ticketPath } from '_/app/route-paths'
import {
	RadioButton as CircleDot,
	WarningCircle as CircleExclamationPoint,
	PauseCircle as CirclePause,
	Clock,
	ArrowBendDownRight as CornerDownRight,
} from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { KindLabel } from '_/components/records/kind'
import { ProgressMeter } from '_/components/records/progress'
import { PriorityGlyph } from '_/components/records/priority'
import { StatusGlyph } from '_/components/records/status'
import { WayfinderChip } from '_/components/records/wayfinder'
import { useShell } from '_/components/shell/shell-context'
import { Gone } from '_/components/states/gone'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { digestDays, digestItems } from './digest'
import { PageHeader, PageScroll } from './page-header'
import { useProjectData } from './use-project'

const timeOf = (date: Date) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' }).format(date)
const dayOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', { weekday: 'short', day: 'numeric', month: 'short' }).format(date)

const names = (titles: readonly string[], limit = 3): string =>
	titles.slice(0, limit).join(', ') + (titles.length > limit ? '…' : '')

const childProgress = (tickets: readonly Ticket[], parentId: string): Progress | undefined => {
	const children = tickets.filter(ticket => ticket.parentId === parentId && ticket.status !== 'cancelled')
	if (children.length === 0) return undefined
	return { done: children.filter(ticket => ticket.status === 'done').length, total: children.length }
}

const planProgress = (tickets: readonly Ticket[], plan: Plan): Progress | undefined => {
	const steps = tickets.filter(ticket => ticket.planId === plan.id && ticket.status !== 'cancelled')
	if (steps.length === 0) return undefined
	return { done: steps.filter(ticket => ticket.status === 'done').length, total: steps.length }
}

const Stat = (props: {
	readonly label: string
	readonly icon: string
	readonly tone: string
	readonly value: JSX.Element
	readonly children: JSX.Element
}) => (
	<div class='border-line bg-raised flex min-w-0 flex-col gap-1 rounded-lg border p-3'>
		<span class='text-muted flex items-center gap-1.5 text-[11px]/4'>
			<Icon svg={props.icon} class={`size-3.5 ${props.tone}`} />
			{props.label}
		</span>
		<span class='text-fg font-mono text-[22px]/7'>{props.value}</span>
		<div class='text-muted line-clamp-3 text-xs text-pretty'>{props.children}</div>
	</div>
)

const OverviewPage = () => {
	const content = useIntlayer('overview')
	const params = useParams<{ readonly project: string }>()
	const shell = useShell()
	const { data, loading, failed, retry } = useProjectData(
		() => params.project,
		['tickets', 'entries', 'decisions', 'plans'],
	)
	const project = () => shell.projects().find(item => item.slug === params.project)
	const now = () => new Date()
	const [marker, setMarker] = createSignal<Date>()

	const markerKey = () => `folio.seen.${shell.workspace().root}.${params.project}`
	createEffect(
		() => markerKey(),
		key => {
			const stored = window.localStorage.getItem(key)
			setMarker(stored ? new Date(stored) : undefined)
		},
	)
	const markSeen = () => {
		const at = new Date()
		window.localStorage.setItem(markerKey(), at.toISOString())
		setMarker(at)
	}
	const isNew = (at: Date): boolean => {
		const seen = marker()
		return seen !== undefined && at > seen
	}
	const dayLabel = (date: Date) => {
		const relative = relativeDay(date, now())
		if (relative === 'today') return content.today.value
		if (relative === 'yesterday') return content.yesterday.value
		return dayOf(date)
	}

	const tickets = () => data()?.tickets ?? []
	const entries = () => data()?.entries ?? []
	const decisions = () => data()?.decisions ?? []
	const docs = () => entries().filter(entry => entry.kind === 'doc')
	const inFlight = createMemo(() => tickets().filter(ticket => ticket.status === 'in_progress'))
	const blocked = createMemo(() => tickets().filter(ticket => ticket.status === 'blocked'))
	const waiting = createMemo(() => tickets().filter(ticket => isDecisionTicket(ticket) && !isTerminal(ticket.status)))
	const proposed = createMemo(() => decisions().filter(decision => decision.status === 'proposed'))
	const digest = createMemo(() => {
		const loaded = data()
		return loaded === undefined
			? []
			: digestDays(digestItems(params.project, loaded.entries, loaded.decisions, loaded.tickets, loaded.plans))
	})
	const lastAgent = createMemo(
		() =>
			entries()
				.filter(entry => entry.kind === 'log' || entry.kind === 'handoff' || entry.kind === 'resolution')
				.sort((left, right) => right.createdAt.getTime() - left.createdAt.getTime())[0],
	)
	const lastAgentAge = createMemo(() => {
		const entry = lastAgent()
		return entry === undefined ? '—' : formatAge(entry.createdAt, now())
	})
	const inFlightSummary = () =>
		inFlight().length === 0 ? content.noInFlight.value : names(inFlight().map(ticket => ticket.title))
	const blockedSummary = () =>
		blocked().length === 0 ? content.noBlocked.value : names(blocked().map(ticket => ticket.title))
	const waitingSummary = () => {
		if (waitingCount() === 0) return content.noWaiting.value
		const parts = [names(waiting().map(ticket => ticket.title))]
		if (proposed().length > 0)
			parts.push(
				proposed()
					.map(decision => decision.reference)
					.join(', '),
			)
		return parts.filter(part => part !== '').join(' · ')
	}
	const lastAgentSummary = () => {
		const entry = lastAgent()
		return entry === undefined ? content.noAgent.value : entryHeadline(entry)
	}
	const newest = (ticketId: string): Date | undefined =>
		entries()
			.filter(entry => entry.ticketId === ticketId)
			.sort((left, right) => right.createdAt.getTime() - left.createdAt.getTime())[0]?.createdAt
	const waitingCount = () => waiting().length + proposed().length

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={project()?.name ?? params.project}
				hint={project()?.description}
				actions={
					<button
						type='button'
						class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center gap-1.5 rounded-[5px] border px-2.5 text-[13px]'
						onClick={markSeen}
					>
						{content.markSeen.value}
					</button>
				}
			/>
			<Show
				when={project()}
				fallback={
					<Gone
						title={content.projectMissing.value}
						detail={content.loadFailed.value}
						backLabel={content.backHome.value}
						backHref={homePath()}
					/>
				}
			>
				<PageScroll class='pt-5'>
					<Show when={failed()}>
						<LoadError message={content.loadFailed.value} onRetry={retry} />
					</Show>
					<Show
						when={data()}
						fallback={
							<Show when={loading()}>
								<RowSkeleton rows={6} />
							</Show>
						}
					>
						{loaded => (
							<>
								<section aria-label={content.inFlight.value} class='grid grid-cols-2 gap-2 xl:grid-cols-4'>
									<Stat
										label={content.inFlight.value}
										icon={CircleDot}
										tone='text-amber'
										value={String(inFlight().length)}
									>
										{inFlightSummary()}
									</Stat>
									<Stat
										label={content.blocked.value}
										icon={CircleExclamationPoint}
										tone='text-red'
										value={String(blocked().length)}
									>
										{blockedSummary()}
									</Stat>
									<Stat
										label={content.waiting.value}
										icon={CirclePause}
										tone='text-blue'
										value={String(waitingCount())}
									>
										{waitingSummary()}
									</Stat>
									<Stat label={content.lastAgent.value} icon={Clock} tone='text-muted' value={lastAgentAge()}>
										{lastAgentSummary()}
									</Stat>
								</section>

								<section class='pt-8' aria-labelledby='overview-digest'>
									<div class='flex items-center gap-2 pb-2'>
										<h2 id='overview-digest' class='text-strong text-[15px] font-semibold'>
											{marker() ? content.sinceLastVisit.value : content.recentActivity.value}
										</h2>
										<span class='text-muted font-mono text-[11px]'>{content.readMarker.value}</span>
									</div>
									<Show
										when={digest().length > 0}
										fallback={<p class='text-muted py-3 text-[13px]'>{content.noDigest.value}</p>}
									>
										<For each={digest()}>
											{day => (
												<div>
													<div class='flex items-center gap-3 pt-3 pb-1'>
														<h3 class='text-strong text-xs font-medium'>{dayLabel(day.date)}</h3>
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
																		<Show
																			when={item.href}
																			fallback={<span class='text-fg text-[13px]/5 select-text'>{item.headline}</span>}
																		>
																			{link => (
																				<a href={link()} class='text-fg text-[13px]/5 hover:underline'>
																					{item.headline}
																				</a>
																			)}
																		</Show>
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
																	<Show when={isNew(item.at)}>
																		<span
																			class='bg-blue mt-1.5 size-1.5 shrink-0 rounded-full'
																			role='img'
																			aria-label='new'
																		/>
																	</Show>
																	<time
																		class='text-faint shrink-0 font-mono text-[11px]'
																		datetime={item.at.toISOString()}
																	>
																		{formatAge(item.at, now())}
																	</time>
																</li>
															)}
														</For>
													</ul>
												</div>
											)}
										</For>
									</Show>
								</section>

								<section class='pt-8' aria-labelledby='overview-in-flight'>
									<div class='flex items-baseline gap-2 pb-2'>
										<h2 id='overview-in-flight' class='text-strong text-[15px] font-semibold'>
											{content.inFlight.value}
										</h2>
										<span class='text-muted font-mono text-[11px]'>{content.inFlightHint.value}</span>
									</div>
									<ul>
										<For
											each={inFlight()}
											fallback={<li class='text-muted py-3 text-[13px]'>{content.noInFlight.value}</li>}
										>
											{ticket => (
												<li class='border-line flex h-10 items-center gap-2 border-b'>
													<PriorityGlyph priority={ticket.priority} />
													<StatusGlyph status={ticket.status} />
													<a
														href={ticketPath(params.project, ticket.slug)}
														class='text-fg min-w-0 truncate text-[13px]'
													>
														{ticket.title}
													</a>
													<span class='text-muted min-w-0 flex-1 truncate text-xs'>
														{ticket.note || content.noStatusNote.value}
													</span>
													<Show when={childProgress(loaded().tickets, ticket.id)}>
														{progress => <ProgressMeter progress={progress()} />}
													</Show>
													<Show when={newest(ticket.id)}>
														{at => (
															<span class='text-muted font-mono text-[11px]'>
																{content.logAge({ age: formatAge(at(), now()) }).value}
															</span>
														)}
													</Show>
												</li>
											)}
										</For>
									</ul>
								</section>

								<section class='pt-8' aria-labelledby='overview-waiting'>
									<div class='flex items-baseline gap-2 pb-2'>
										<h2 id='overview-waiting' class='text-strong text-[15px] font-semibold'>
											{content.waiting.value}
										</h2>
										<span class='text-muted font-mono text-[11px]'>{content.waitingHint.value}</span>
									</div>
									<ul>
										<For
											each={waiting()}
											fallback={<li class='text-muted py-3 text-[13px]'>{content.noWaiting.value}</li>}
										>
											{ticket => (
												<li class='border-line flex h-10 items-center gap-2 border-b'>
													<Show when={ticket.wayfinder}>{kind => <WayfinderChip kind={kind()} />}</Show>
													<a
														href={ticketPath(params.project, ticket.slug)}
														class='text-fg min-w-0 truncate text-[13px]'
													>
														{ticket.title}
													</a>
													<span class='flex-1' />
													<a
														href={ticketPath(params.project, ticket.slug)}
														class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 items-center gap-1.5 rounded-[5px] border px-2 text-[13px]'
													>
														{content.recordAnswer.value}
													</a>
												</li>
											)}
										</For>
									</ul>
									<Show when={proposed().length > 0}>
										<ul>
											<For each={proposed()}>
												{decision => (
													<li class='border-line flex h-10 items-center gap-2 border-b'>
														<span class='border-line text-muted border px-1 font-mono text-[10px]'>
															{content.proposed.value}
														</span>
														<a
															href={decisionPath(params.project, decision.number)}
															class='text-fg min-w-0 truncate text-[13px]'
														>
															{decision.reference} · {decision.title}
														</a>
													</li>
												)}
											</For>
										</ul>
									</Show>
								</section>

								<div class='grid grid-cols-1 gap-10 pt-8 xl:grid-cols-2'>
									<section aria-labelledby='overview-docs'>
										<h2 id='overview-docs' class='text-strong pb-2 text-[15px] font-medium'>
											{content.recentDocs.value}
										</h2>
										<ul>
											<For
												each={docs().slice(0, 4)}
												fallback={<li class='text-muted py-3 text-[13px]'>{content.noDocs.value}</li>}
											>
												{doc => (
													<li class='border-line border-b py-2.5'>
														<a
															href={docPath(params.project, doc.slug)}
															class='text-fg block text-[13px] hover:underline'
														>
															{doc.title || entryHeadline(doc)}
														</a>
														<p class='text-muted line-clamp-2 text-xs text-pretty'>{entryHeadline(doc)}</p>
														<span class='text-faint font-mono text-[11px]'>
															{doc.slug} · {content.updated({ age: formatAge(doc.updatedAt, now()) }).value}
														</span>
													</li>
												)}
											</For>
										</ul>
									</section>
									<section aria-labelledby='overview-progress'>
										<h2 id='overview-progress' class='text-strong pb-2 text-[15px] font-medium'>
											{content.progress.value}
										</h2>
										<ul>
											<For
												each={loaded().plans.filter(isOpenPlan)}
												fallback={<li class='text-muted py-3 text-[13px]'>{content.noPlans.value}</li>}
											>
												{plan => (
													<li class='border-line flex h-10 items-center gap-2 border-b'>
														<a
															href={planPath(params.project, plan.slug)}
															class='text-fg min-w-0 flex-1 truncate text-[13px]'
														>
															{plan.title}
														</a>
														<Show when={planProgress(loaded().tickets, plan)}>
															{progress => <ProgressMeter progress={progress()} />}
														</Show>
													</li>
												)}
											</For>
										</ul>
									</section>
								</div>
							</>
						)}
					</Show>
				</PageScroll>
			</Show>
		</div>
	)
}

export { OverviewPage }
