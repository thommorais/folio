import { formatAge } from '@thom/desktop-core/domain/age'
import type { InboxItem, RecentRecord } from '@thom/desktop-core/domain/activity'
import { projectMark, projectPulse } from '@thom/desktop-core/domain/project'
import { ok, type Safe } from '@thom/safe-return'
import { onSettled, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'
import { projectPath } from '_/app/route-paths'
import { GitBranch } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { KindGlyph } from '_/components/records/kind'
import { StatusGlyph } from '_/components/records/status'
import { useShell } from '_/components/shell/shell-context'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { PageHeader } from '_/features/project/page-header'
import { type HomeData, homeMachine, type ProjectSummary } from './home.machine'

const RECENT_LIMIT = 5

const GUTTER = 'pr-6 pl-[calc(var(--shell-inset,0px)+1.5rem)]'
const RECORD_GRID = `${GUTTER} grid grid-cols-[1.25rem_minmax(0,1fr)_5.5rem] gap-x-3`
const PROJECT_GRID = `${GUTTER} grid grid-cols-[1.25rem_minmax(0,13rem)_minmax(0,1fr)_4rem_5.5rem] items-center gap-x-3`

const Age = (props: { readonly at: Date; readonly now: Date; readonly class?: string }) => (
	<time
		class={`text-muted text-right font-mono text-[11px] tabular-nums ${props.class ?? ''}`}
		datetime={props.at.toISOString()}
	>
		{formatAge(props.at, props.now)}
	</time>
)

const SectionBar = (props: { readonly id: string; readonly title: string; readonly hint?: string }) => (
	<div class={`border-line bg-dim/40 flex h-9 items-center gap-2 border-b ${GUTTER}`}>
		<h2 id={props.id} class='text-strong text-[13px] font-medium'>
			{props.title}
		</h2>
		<Show when={props.hint}>
			<span class='text-muted font-mono text-[11px]'>{props.hint}</span>
		</Show>
	</div>
)

const EmptyRow = (props: { readonly text: string }) => (
	<li class={`border-line text-muted flex h-10 items-center border-b text-[13px] ${GUTTER}`}>{props.text}</li>
)

const NeedsYouRow = (props: { readonly item: InboxItem; readonly now: Date }) => (
	<li class={`border-line h-13 items-center border-b ${RECORD_GRID}`}>
		<KindGlyph kind={props.item.kind} class='justify-self-center' />
		<span class='flex min-w-0 flex-col gap-0.5'>
			<span class='text-fg truncate text-[13px]'>
				{props.item.title} · {props.item.projectName}
			</span>
			<Show when={props.item.preview}>
				<span class='text-muted truncate text-xs'>{props.item.preview}</span>
			</Show>
		</span>
		<Age at={props.item.at} now={props.now} />
	</li>
)

const ProjectRow = (props: { readonly summary: ProjectSummary; readonly now: Date }) => {
	const content = useIntlayer('home')
	const last = () => props.summary.pulse.lastActivity
	const inFlight = () => props.summary.pulse.inFlight

	return (
		<li class='border-line border-b'>
			<a
				href={projectPath(props.summary.project.slug)}
				class={`hover:bg-dim/50 h-10 focus-visible:-outline-offset-2 ${PROJECT_GRID}`}
			>
				<span
					aria-hidden='true'
					class='border-line text-muted flex size-5 items-center justify-center border font-mono text-[11px]'
				>
					{projectMark(props.summary.project)}
				</span>
				<span class='text-fg truncate text-[13px] font-medium'>{props.summary.project.name}</span>
				<span class='text-muted truncate text-xs'>{props.summary.project.description}</span>
				<span>
					<span
						aria-hidden='true'
						class={`flex items-center gap-1.5 font-mono text-[11px] tabular-nums ${inFlight() > 0 ? 'text-fg' : 'text-faint'}`}
					>
						<StatusGlyph status='in_progress' class={inFlight() > 0 ? 'size-3.5' : 'text-faint size-3.5'} />
						{inFlight()}
					</span>
					<span class='sr-only'>{content.inFlight({ count: String(inFlight()) }).value}</span>
				</span>
				<span class='flex items-center justify-end'>
					<Show when={last()} fallback={<span class='sr-only'>{content.noActivity.value}</span>}>
						{at => (
							<>
								<span aria-hidden='true' class='text-muted font-mono text-[11px] tabular-nums'>
									{formatAge(at(), props.now)}
								</span>
								<span class='sr-only'>{content.lastActivity({ age: formatAge(at(), props.now) }).value}</span>
							</>
						)}
					</Show>
				</span>
			</a>
		</li>
	)
}

const RecentRow = (props: { readonly record: RecentRecord; readonly now: Date }) => (
	<li class={`border-line border-b py-2.5 ${RECORD_GRID}`}>
		<KindGlyph kind={props.record.kind} class='mt-0.5 justify-self-center' />
		<span class='flex min-w-0 flex-col gap-0.5'>
			<span class='text-fg text-[13px]/5'>{props.record.headline}</span>
			<span class='text-muted flex min-w-0 items-center gap-2 text-xs'>
				<span class='truncate'>
					{props.record.ticketTitle
						? `${props.record.projectName} › ${props.record.ticketTitle}`
						: props.record.projectName}
				</span>
				<Show when={props.record.branch}>
					<span class='flex shrink-0 items-center gap-1 font-mono text-[11px]'>
						<Icon svg={GitBranch} class='size-3' />
						{props.record.branch}
					</span>
				</Show>
			</span>
		</span>
		<Age at={props.record.at} now={props.now} class='leading-5' />
	</li>
)

const HomePage = () => {
	const content = useIntlayer('home')
	const shell = useShell()
	onSettled(shell.inbox.refresh)
	const { clock, entries, projects, tickets } = useContainer()
	const [snapshot, send] = useActor(
		homeMachine.provide({
			actors: {
				load: fromPromise(async (): Promise<Safe<HomeData, string>> => {
					const listed = await projects.list()
					if (!listed.success) return listed
					const active = listed.data.filter(project => !project.archived)
					const [recent, ticketLists] = await Promise.all([
						entries.recent(RECENT_LIMIT),
						Promise.all(active.map(project => tickets.list(project.slug, { includeArchived: false }))),
					])
					if (!recent.success) return recent
					const failedList = ticketLists.find(list => !list.success)
					if (failedList && !failedList.success) return failedList

					return ok({
						projects: active.map((project, index) => {
							const list = ticketLists[index]
							return { project, pulse: projectPulse(list?.success ? list.data : []) }
						}),
						recent: recent.data,
					})
				}),
			},
		}),
	)
	const now = () => clock.now()
	const data = () => snapshot().context.data

	return (
		<div class='flex h-full flex-col'>
			<PageHeader title={content.title.value} hint={shell.workspace().name} />
			<div class='min-h-0 flex-1 overflow-y-auto pb-12'>
				<Show when={snapshot().matches('failed')}>
					<LoadError class='m-6' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show
					when={data()}
					fallback={
						<Show when={snapshot().matches('loading')}>
							<RowSkeleton class='p-6' />
						</Show>
					}
				>
					{loaded => (
						<>
							<Show when={shell.inbox.available && shell.inbox.unread()}>
								{needsYou => (
									<section aria-labelledby='home-needs-you'>
										<SectionBar
											id='home-needs-you'
											title={content.needsYou.value}
											hint={content.needsYouHint({ count: String(needsYou().length) }).value}
										/>
										<ul>
											<For each={needsYou()} fallback={<EmptyRow text={content.needsYouEmpty.value} />}>
												{item => <NeedsYouRow item={item} now={now()} />}
											</For>
										</ul>
									</section>
								)}
							</Show>
							<section aria-labelledby='home-projects'>
								<div class={`border-line bg-dim/40 h-9 border-b ${PROJECT_GRID}`}>
									<h2 id='home-projects' class='text-strong col-span-3 text-[13px] font-medium'>
										{content.projects.value}
									</h2>
									<span aria-hidden='true' class='text-muted text-[11px]'>
										{content.inFlightColumn.value}
									</span>
									<span aria-hidden='true' class='text-muted text-right text-[11px]'>
										{content.activityColumn.value}
									</span>
								</div>
								<ul>
									<For each={loaded().projects} fallback={<EmptyRow text={content.projectsEmpty.value} />}>
										{summary => <ProjectRow summary={summary} now={now()} />}
									</For>
								</ul>
							</section>
							<section aria-labelledby='home-recent'>
								<SectionBar id='home-recent' title={content.recent.value} />
								<ul>
									<For each={loaded().recent} fallback={<EmptyRow text={content.recentEmpty.value} />}>
										{record => <RecentRow record={record} now={now()} />}
									</For>
								</ul>
							</section>
						</>
					)}
				</Show>
			</div>
		</div>
	)
}

export { HomePage }
