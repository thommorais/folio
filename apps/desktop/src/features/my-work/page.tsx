import { TICKET_STATUSES, type TicketStatus } from '@thom/desktop-core/domain/ticket'
import { err, ok, type Safe } from '@thom/safe-return'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { ticketPath } from '_/app/route-paths'
import { useShell } from '_/components/shell/shell-context'
import { StatusGlyph } from '_/components/records/status'
import { TagChip } from '_/components/ui/tag-chip'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { PageHeader } from '_/features/project/page-header'
import { type WorkTicket, workMachine } from './work.machine'

type GroupBy = 'status' | 'project'

const loadWork = async (container: ReturnType<typeof useContainer>): Promise<Safe<readonly WorkTicket[], string>> => {
	const projects = await container.projects.list()
	if (!projects.success) return err(projects.error)
	const active = projects.data.filter(project => !project.archived)
	const lists = await Promise.all(
		active.map(project => container.tickets.list(project.slug, { includeArchived: false })),
	)
	const failed = lists.find(list => !list.success)
	if (failed && !failed.success) return err(failed.error)

	return ok(
		active.flatMap((project, index) => {
			const list = lists[index]
			return list?.success ? list.data.map(ticket => ({ project, ticket })) : []
		}),
	)
}

const MyWorkPage = () => {
	const content = useIntlayer('my-work')
	const container = useContainer()
	const shell = useShell()
	const account = container.account?.current()
	const user = createMemo(() => account?.name ?? shell.workspace().user ?? '')
	const [groupBy, setGroupBy] = createSignal<GroupBy>('status')
	const [snapshot, send] = useActor(
		workMachine.provide({
			actors: {
				load: fromPromise(() => loadWork(container)),
			},
		}),
	)
	const mine = createMemo(() => {
		const name = user().trim().toLowerCase()
		if (name === '') return []
		return (snapshot().context.items ?? []).filter(item => item.ticket.assignee.trim().toLowerCase() === name)
	})
	const groups = createMemo(() => {
		const map = new Map<string, WorkTicket[]>()
		for (const item of mine()) {
			const key = groupBy() === 'status' ? item.ticket.status : item.project.slug
			map.set(key, [...(map.get(key) ?? []), item])
		}
		return [...map.entries()]
	})
	const counts = () => {
		const count = (status: TicketStatus) => mine().filter(item => item.ticket.status === status).length
		return content.counts({
			open: String(count('open')),
			progress: String(count('in_progress')),
			blocked: String(count('blocked')),
			pending: String(count('pending')),
			done: String(count('done')),
		}).value
	}
	const titleOf = (item: WorkTicket) => item.ticket.title
	const linkOf = (item: WorkTicket) => ticketPath(item.project.slug, item.ticket.slug)
	const statusName = (status: TicketStatus) => status.replace('_', ' ')
	useDataRefresh(() => send({ type: 'RETRY' }))

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={content.title.value}
				hint={content.hint({ name: user() || 'you' }).value}
				actions={
					<div class='bg-dim flex h-7 items-center'>
						<For each={['status', 'project'] as const}>
							{mode => (
								<button
									type='button'
									aria-pressed={groupBy() === mode ? 'true' : 'false'}
									class='text-muted aria-pressed:bg-canvas aria-pressed:text-fg h-full px-2 text-[13px]'
									onClick={() => setGroupBy(mode)}
								>
									{mode === 'status' ? content.byStatus.value : content.byProject.value}
								</button>
							)}
						</For>
					</div>
				}
			/>
			<div class='h-full overflow-y-auto'>
				<div class='mx-auto flex w-full max-w-220 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16'>
					<Show when={snapshot().matches('failed')}>
						<LoadError class='mt-5' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
					</Show>
					<Show when={!snapshot().matches('loading')} fallback={<RowSkeleton class='pt-5' rows={5} />}>
						<Show
							when={mine().length > 0}
							fallback={
								<div class='flex flex-col items-start gap-2 pt-10'>
									<h2 class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</h2>
									<p class='text-muted max-w-96 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
									<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>{content.emptyHint.value}</code>
								</div>
							}
						>
							<For each={groups()}>
								{([key, group]) => (
									<section class='pt-4'>
										<div class='border-line flex h-8 items-center gap-2 border-b'>
											<Show when={groupBy() === 'status' && TICKET_STATUSES.includes(key as TicketStatus)}>
												<StatusGlyph status={key as TicketStatus} />
											</Show>
											<h2 class='text-fg text-[13px] font-medium'>
												{groupBy() === 'status' ? statusName(key as TicketStatus) : (group[0]?.project.name ?? key)}
											</h2>
											<span class='text-muted font-mono text-[11px]'>{String(group.length)}</span>
										</div>
										<ul>
											<For each={group}>
												{item => (
													<li class='border-line flex h-8 items-center gap-2 border-b'>
														<StatusGlyph status={item.ticket.status} />
														<a href={linkOf(item)} class='text-fg min-w-0 truncate text-[13px]'>
															{titleOf(item)}
														</a>
														<span class='text-muted min-w-0 flex-1 truncate text-xs'>
															{item.ticket.note || content.noStatusNote.value}
														</span>
														<For each={item.ticket.tags}>{tag => <TagChip>{tag}</TagChip>}</For>
														<Show when={groupBy() === 'status'}>
															<span class='text-muted shrink-0 text-xs'>{item.project.name}</span>
														</Show>
														<Show when={item.ticket.dueDate}>
															{date => (
																<time class='text-faint shrink-0 font-mono text-[11px]' datetime={date().toISOString()}>
																	{new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short' }).format(date())}
																</time>
															)}
														</Show>
													</li>
												)}
											</For>
										</ul>
									</section>
								)}
							</For>
							<p class='text-muted pt-6 font-mono text-[11px]'>{counts()}</p>
						</Show>
					</Show>
				</div>
			</div>
		</div>
	)
}

export { MyWorkPage }
