import type { Feedback, FeedbackStatus } from '@thom/desktop-core/domain/feedback'
import { groupFeedbackByPage } from '@thom/desktop-core/domain/feedback'
import { useNavigate, useParams } from '@solidjs/router'
import { useContainer } from '_/app/container'
import { createMemo, createSignal, For, onSettled, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { ticketPath } from '_/app/route-paths'
import { Globe, ChatTextThin as MessageSquare, ChatCenteredText as MessageSquareText } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { PageHeader } from '_/features/project/page-header'
import { useNotify } from '_/components/ui/notice'
import { OptionSwitch } from '_/components/ui/option-switch'
import { useProjectData } from '_/features/project/use-project'

const dayOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' }).format(date)

const FeedbackPage = () => {
	const content = useIntlayer('feedback')
	const params = useParams<{ readonly project: string }>()
	const { feedback, tickets: ticketPort } = useContainer()
	const navigate = useNavigate()
	const { data, loading, failed, retry } = useProjectData(() => params.project, ['feedback', 'tickets'])
	const [pendingId, setPendingId] = createSignal<string>()
	const [actionError, setActionError] = createSignal(false)
	const notices = useIntlayer('notice')
	const notify = useNotify()
	let mounted = true
	onSettled(() => () => {
		mounted = false
	})
	const reopen = async (project: string, id: string) => {
		const result = await feedback.reopen(project, id)
		if (!result.success) {
			notify({ text: notices.undoFailed.value, undo: () => void reopen(project, id) })
			return
		}
		if (mounted) retry()
	}
	const act = async (item: Feedback, action: 'resolve' | 'dismiss') => {
		const project = params.project
		setPendingId(item.id)
		setActionError(false)
		const result =
			action === 'resolve'
				? await feedback.resolve(params.project, item.id)
				: await feedback.dismiss(params.project, item.id)
		setPendingId(undefined)
		if (!result.success) {
			setActionError(true)
			return
		}
		notify({
			text: action === 'resolve' ? content.resolvedNotice.value : content.dismissedNotice.value,
			undo: () => void reopen(project, item.id),
		})
		retry()
	}
	const createTicket = async (item: Feedback) => {
		setPendingId(item.id)
		setActionError(false)
		const created = await ticketPort.create(params.project, {
			title: item.content.slice(0, 80),
			body: `${item.content}\n\nPage: ${item.page}`,
			priority: 'medium',
		})
		if (!created.success) {
			setPendingId(undefined)
			setActionError(true)
			return
		}
		const linked = await feedback.linkIssue(params.project, item.id, created.data.slug)
		setPendingId(undefined)
		if (!linked.success) {
			setActionError(true)
			return
		}
		retry()
		navigate(ticketPath(params.project, created.data.slug))
	}
	const [status, setStatus] = createSignal<FeedbackStatus>('open')
	const all = () => data()?.feedback ?? []
	const items = createMemo(() => all().filter(item => item.status === status()))
	const groups = createMemo(() => groupFeedbackByPage(items()))
	const tickets = () => data()?.tickets ?? []
	const ticketTitle = (feedback: Feedback) =>
		feedback.ticketId === undefined ? undefined : tickets().find(ticket => ticket.id === feedback.ticketId)
	const countOf = (wanted: FeedbackStatus) => all().filter(item => item.status === wanted).length
	const statuses = () => [
		{ value: 'open' as const, label: content.open.value, count: countOf('open') },
		{ value: 'resolved' as const, label: content.resolved.value, count: countOf('resolved') },
		{ value: 'dismissed' as const, label: content.dismissed.value, count: countOf('dismissed') },
	]

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={content.title.value}
				actions={<OptionSwitch options={statuses()} value={status()} onChange={setStatus} />}
			/>
			<div class='h-full overflow-y-auto'>
				<div class='mx-auto flex w-full max-w-220 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16'>
					<Show when={actionError()}>
						<p role='alert' class='text-red pt-3 text-xs'>
							{content.actionFailed.value}
						</p>
					</Show>
					<Show when={failed()}>
						<LoadError class='mt-5' message={content.loadFailed.value} onRetry={retry} />
					</Show>
					<Show when={!loading()} fallback={<RowSkeleton class='pt-5' rows={4} />}>
						<Show
							when={groups().length > 0}
							fallback={
								all().length > 0 ? (
									<p class='text-muted pt-6 text-[13px]'>{content.emptyStatus.value}</p>
								) : (
									<div class='flex flex-col items-start gap-2 pt-10'>
										<Icon svg={MessageSquare} class='text-muted size-5' />
										<h2 class='text-strong text-[15px] font-semibold'>{content.emptyTitle.value}</h2>
										<p class='text-muted max-w-96 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
									</div>
								)
							}
						>
							<For each={groups()}>
								{group => (
									<section class='pt-4'>
										<div class='border-line flex items-center gap-2 border-b pb-1'>
											<Icon svg={Globe} class='text-muted size-3.5' />
											<h2 class='text-strong text-[13px] font-medium'>{group.host}</h2>
											<span class='text-muted truncate font-mono text-[11px]'>{group.page}</span>
											<span class='flex-1' />
											<span class='text-muted font-mono text-[11px]'>
												{group.items.length === 1
													? content.oneItem.value
													: content.items({ count: String(group.items.length) }).value}
											</span>
										</div>
										<ul>
											<For each={group.items}>
												{item => (
													<li class='border-line flex h-14 items-center gap-3 border-b'>
														<span class='text-muted flex w-20 shrink-0 items-center gap-1.5 font-mono text-[11px]'>
															<Icon svg={item.kind === 'doc' ? MessageSquareText : MessageSquare} class='size-3.5' />
															{item.kind === 'doc' ? content.doc.value : content.thread.value}
														</span>
														<span class='flex min-w-0 flex-1 flex-col'>
															<span class='text-fg truncate text-[13px]'>{item.content}</span>
															<span class='text-muted text-xs'>
																{item.author || 'local'} · {dayOf(item.createdAt)} ·{' '}
																{item.messages.length === 1
																	? content.oneReply.value
																	: content.replies({ count: String(item.messages.length) }).value}
															</span>
														</span>
														<Show when={ticketTitle(item)}>
															{ticket => (
																<a
																	href={ticketPath(params.project, ticket().slug)}
																	class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 shrink-0 items-center rounded-[5px] border px-2 text-[13px]'
																>
																	{content.openTicket.value}
																</a>
															)}
														</Show>
														<Show when={item.status === 'open'}>
															<Show when={ticketTitle(item) === undefined}>
																<button
																	type='button'
																	class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 shrink-0 items-center rounded-[5px] border px-2 text-[12px] disabled:opacity-50'
																	disabled={pendingId() !== undefined}
																	onClick={() => void createTicket(item)}
																>
																	{content.createTicket.value}
																</button>
															</Show>
															<button
																type='button'
																class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7 shrink-0 items-center rounded-[5px] border px-2 text-[12px] disabled:opacity-50'
																disabled={pendingId() !== undefined}
																onClick={() => void act(item, 'resolve')}
															>
																{content.resolve.value}
															</button>
															<button
																type='button'
																class='text-muted hover:text-fg h-7 shrink-0 px-1.5 text-[12px] disabled:opacity-50'
																disabled={pendingId() !== undefined}
																onClick={() => void act(item, 'dismiss')}
															>
																{content.dismiss.value}
															</button>
														</Show>
													</li>
												)}
											</For>
										</ul>
									</section>
								)}
							</For>
						</Show>
					</Show>
				</div>
			</div>
		</div>
	)
}

export { FeedbackPage }
