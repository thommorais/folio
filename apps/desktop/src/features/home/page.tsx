import { formatAge } from '@thom/desktop-core/domain/age'
import type { InboxItem, RecentRecord } from '@thom/desktop-core/domain/activity'
import { projectMark, projectPulse } from '@thom/desktop-core/domain/project'
import { ok, type Safe } from '@thom/safe-return'
import { CornerDownRight, GitBranch } from 'lucide-static'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'
import { projectPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { KindLabel } from '_/components/records/kind'
import { StatusGlyph } from '_/components/records/status'
import { useShell } from '_/components/shell/shell-context'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { SectionHeading } from '_/components/ui/section-heading'
import { type HomeData, homeMachine, type ProjectSummary } from './home.machine'

const RECENT_LIMIT = 5

const NeedsYouRow = (props: { readonly item: InboxItem; readonly now: Date }) => {
	const content = useIntlayer('home')

	return (
		<li class='border-line flex h-13 items-center gap-3 border-b px-3'>
			<span
				class={`size-1.5 shrink-0 rounded-full ${props.item.unread ? 'bg-blue' : ''}`}
				role={props.item.unread ? 'img' : undefined}
				aria-label={props.item.unread ? content.unread.value : undefined}
			/>
			<KindLabel kind={props.item.kind} />
			<span class='flex min-w-0 flex-1 flex-col gap-0.5'>
				<span class='text-fg truncate text-[13px]'>
					{props.item.title} · {props.item.projectName}
				</span>
				<Show when={props.item.preview}>
					<span class='text-muted truncate text-xs'>{props.item.preview}</span>
				</Show>
			</span>
			<time class='text-muted font-mono text-[11px]' datetime={props.item.at.toISOString()}>
				{formatAge(props.item.at, props.now)}
			</time>
		</li>
	)
}

const ProjectRow = (props: { readonly summary: ProjectSummary; readonly now: Date }) => {
	const content = useIntlayer('home')
	const last = () => props.summary.pulse.lastActivity

	return (
		<li class='border-line border-b'>
			<a href={projectPath(props.summary.project.slug)} class='hover:bg-dim/50 flex h-13 items-center gap-3.5 px-1'>
				<span
					aria-hidden='true'
					class='border-line text-fg flex size-5.5 shrink-0 items-center justify-center border font-mono text-[11px]'
				>
					{projectMark(props.summary.project)}
				</span>
				<span class='flex min-w-0 flex-1 flex-col gap-0.5'>
					<span class='text-fg text-[13px] font-medium'>{props.summary.project.name}</span>
					<Show when={props.summary.project.description}>
						<span class='text-muted truncate text-xs'>{props.summary.project.description}</span>
					</Show>
				</span>
				<span class='text-muted flex shrink-0 items-center gap-3 font-mono text-[11px]'>
					<StatusGlyph status='in_progress' />
					<span>{content.inFlight({ count: String(props.summary.pulse.inFlight) }).value}</span>
					<span>
						<Show when={last()} fallback={content.noActivity.value}>
							{at => <>{content.lastActivity({ age: formatAge(at(), props.now) }).value}</>}
						</Show>
					</span>
				</span>
			</a>
		</li>
	)
}

const RecentRow = (props: { readonly record: RecentRecord; readonly now: Date }) => (
	<li class='border-line flex gap-3 border-b py-2.5'>
		<time class='text-faint w-10 shrink-0 font-mono text-[11px]/5' datetime={props.record.at.toISOString()}>
			{formatAge(props.record.at, props.now)}
		</time>
		<KindLabel kind={props.record.kind} class='h-5' />
		<span class='flex min-w-0 flex-1 flex-col gap-1'>
			<span class='text-fg text-[13px]/5'>{props.record.headline}</span>
			<span class='flex items-center gap-2'>
				<Icon svg={CornerDownRight} class='text-faint size-3' />
				<span class='text-muted text-xs'>
					{props.record.ticketTitle
						? `${props.record.projectName} › ${props.record.ticketTitle}`
						: props.record.projectName}
				</span>
				<Show when={props.record.branch}>
					<span class='text-muted flex items-center gap-1 font-mono text-[11px]'>
						<Icon svg={GitBranch} class='size-3' />
						{props.record.branch}
					</span>
				</Show>
			</span>
		</span>
	</li>
)

const HomePage = () => {
	const content = useIntlayer('home')
	const shell = useShell()
	const { clock, entries, inbox, projects, tickets } = useContainer()
	const [snapshot, send] = useActor(
		homeMachine.provide({
			actors: {
				load: fromPromise(async (): Promise<Safe<HomeData, string>> => {
					const listed = await projects.list()
					if (!listed.success) return listed
					const active = listed.data.filter(project => !project.archived)
					const [items, recent, ticketLists] = await Promise.all([
						inbox?.list(),
						entries.recent(RECENT_LIMIT),
						Promise.all(active.map(project => tickets.list(project.slug, { includeArchived: false }))),
					])
					if (!recent.success) return recent
					const failedList = ticketLists.find(list => !list.success)
					if (failedList && !failedList.success) return failedList

					return ok({
						...(items ? { needsYou: items.success ? items.data.filter(item => item.unread) : [] } : {}),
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
		<div class='h-full overflow-y-auto px-[max(2rem,var(--shell-inset,0px))]'>
			<div class='mx-auto flex w-full max-w-220 flex-col gap-5 pb-12'>
				<header data-tauri-drag-region class='border-line flex h-16 items-center gap-3 border-b'>
					<h1 class='text-fg text-lg font-medium'>{content.title.value}</h1>
					<span class='text-muted text-xs'>{shell.workspace().name}</span>
				</header>
				<Show when={snapshot().matches('failed')}>
					<LoadError message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show when={data()} fallback={<Show when={snapshot().matches('loading')}><RowSkeleton /></Show>}>
					{loaded => (
						<>
							<Show when={loaded().needsYou}>
								{needsYou => (
									<section aria-labelledby='home-needs-you'>
										<SectionHeading
											id='home-needs-you'
											title={content.needsYou.value}
											hint={content.needsYouHint({ count: String(needsYou().length) }).value}
										/>
										<ul>
											<For
												each={needsYou()}
												fallback={<li class='text-muted py-3 text-[13px]'>{content.needsYouEmpty.value}</li>}
											>
												{item => <NeedsYouRow item={item} now={now()} />}
											</For>
										</ul>
									</section>
								)}
							</Show>
							<section aria-labelledby='home-projects'>
								<SectionHeading id='home-projects' title={content.projects.value} hint={content.projectsHint.value} />
								<ul>
									<For
										each={loaded().projects}
										fallback={<li class='text-muted py-3 text-[13px]'>{content.projectsEmpty.value}</li>}
									>
										{summary => <ProjectRow summary={summary} now={now()} />}
									</For>
								</ul>
							</section>
							<section aria-labelledby='home-recent'>
								<SectionHeading id='home-recent' title={content.recent.value} hint={content.recentHint.value} />
								<ul>
									<For
										each={loaded().recent}
										fallback={<li class='text-muted py-3 text-[13px]'>{content.recentEmpty.value}</li>}
									>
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
