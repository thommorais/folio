import { dayOf, formatDay } from '@thom/desktop-core/domain/day'
import { TICKET_STATUSES, type TicketStatus } from '@thom/desktop-core/domain/ticket'
import { err, ok, type Safe } from '@thom/safe-return'
import { createMemo, createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { ticketPath } from '_/app/route-paths'
import { useUserName } from '_/app/use-user-name'
import { CaretDown as ChevronDown, CaretRight as ChevronRight } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { PriorityGlyph } from '_/components/records/priority'
import { StatusGlyph } from '_/components/records/status'
import { TagChip } from '_/components/ui/tag-chip'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { OptionSwitch } from '_/components/ui/option-switch'
import { PageHeader } from '_/features/project/page-header'
import { type WorkTicket, workMachine } from './work.machine'

type GroupBy = 'status' | 'project'

const GROUP_ORDER: readonly TicketStatus[] = ['in_progress', 'blocked', 'pending', 'open', 'done', 'cancelled']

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
	const user = useUserName()
	const [groupBy, setGroupBy] = createSignal<GroupBy>('status')
	const [closed, setClosed] = createSignal<ReadonlySet<string>>(new Set(['status:done']))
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
		if (groupBy() === 'project') return [...map.entries()]
		return GROUP_ORDER.flatMap((status): [string, WorkTicket[]][] => {
			const group = map.get(status)
			return group ? [[status, group]] : []
		})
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
	const groupId = (key: string) => `${groupBy()}:${key}`
	const isOpen = (key: string) => !closed().has(groupId(key))
	const toggle = (key: string) => {
		const id = groupId(key)
		setClosed(current => new Set(current.has(id) ? [...current].filter(item => item !== id) : [...current, id]))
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
					<OptionSwitch
						options={[
							{ value: 'status', label: content.byStatus.value },
							{ value: 'project', label: content.byProject.value },
						]}
						value={groupBy()}
						onChange={setGroupBy}
					/>
				}
			/>
			<div class='min-h-0 flex-1 overflow-y-auto'>
				<div class='flex w-full flex-col pb-6'>
					<Show when={snapshot().matches('failed')}>
						<LoadError class='mx-6 mt-5' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
					</Show>
					<Show when={!snapshot().matches('loading')} fallback={<RowSkeleton class='px-6 pt-5' rows={5} />}>
						<Show
							when={mine().length > 0}
							fallback={
								<div class='flex flex-col items-start gap-2 pt-10 pr-4 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
									<h2 class='text-strong text-[15px] font-semibold'>{content.emptyTitle.value}</h2>
									<p class='text-muted max-w-96 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
									<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>{content.emptyHint.value}</code>
								</div>
							}
						>
							<For each={groups()}>
								{([key, group]) => (
									<section class='pt-4'>
										<h2 class='border-line border-b'>
											<button
												type='button'
												aria-expanded={isOpen(key) ? 'true' : 'false'}
												class='group flex h-8 w-full items-center gap-2 pr-4 pl-[calc(var(--shell-inset,0px)+1.5rem)] text-left focus-visible:-outline-offset-2'
												onClick={() => toggle(key)}
											>
												<Show when={groupBy() === 'status' && TICKET_STATUSES.includes(key as TicketStatus)}>
													<StatusGlyph status={key as TicketStatus} />
												</Show>
												<span class='text-fg text-[13px] font-medium'>
													{groupBy() === 'status' ? statusName(key as TicketStatus) : (group[0]?.project.name ?? key)}
												</span>
												<span class='text-muted font-mono text-[11px]'>{String(group.length)}</span>
												<span class='text-muted group-hover:text-fg ml-auto flex'>
													<Icon svg={isOpen(key) ? ChevronDown : ChevronRight} class='size-3.5' />
												</span>
											</button>
										</h2>
										<Show when={isOpen(key)}>
											<ul>
												<For each={group}>
													{item => (
														<li class='border-line flex h-8 items-center gap-2 border-b pr-4 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
															<PriorityGlyph priority={item.ticket.priority} />
															<Show when={groupBy() === 'project'}>
																<StatusGlyph status={item.ticket.status} />
															</Show>
															<a href={linkOf(item)} class='text-fg min-w-0 truncate text-[13px]'>
																{titleOf(item)}
															</a>
															<span class='text-muted min-w-0 flex-1 truncate text-xs'>{item.ticket.note}</span>
															<For each={item.ticket.tags}>{tag => <TagChip>{tag}</TagChip>}</For>
															<Show when={groupBy() === 'status'}>
																<span class='text-muted shrink-0 text-xs'>{item.project.name}</span>
															</Show>
															<Show when={item.ticket.dueDate}>
																{date => (
																	<time class='text-faint shrink-0 font-mono text-[11px]' datetime={dayOf(date())}>
																		{formatDay(date(), { year: false })}
																	</time>
																)}
															</Show>
														</li>
													)}
												</For>
											</ul>
										</Show>
									</section>
								)}
							</For>
						</Show>
					</Show>
				</div>
			</div>
			<Show when={mine().length > 0}>
				<footer class='border-line text-muted flex h-8 shrink-0 items-center border-t pr-4 pl-[calc(var(--shell-inset,0px)+1.5rem)] font-mono text-[11px]'>
					{counts()}
				</footer>
			</Show>
		</div>
	)
}

export { MyWorkPage }
