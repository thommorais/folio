import { formatAge } from '@thom/desktop-core/domain/age'
import type { ActivityKind, InboxItem } from '@thom/desktop-core/domain/activity'
import { createSignal, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'
import { markAllRead, markRead, readIds } from '_/app/inbox'
import { KindLabel } from '_/components/records/kind'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Hint } from '_/components/ui/keycap'
import { PageHeader } from '_/features/project/page-header'
import { inboxMachine } from './inbox.machine'

type GroupBy = 'project' | 'kind'

const KIND_ORDER: readonly ActivityKind[] = ['interview', 'handoff', 'feedback', 'verify']

const groupKey = (item: InboxItem, groupBy: GroupBy): string =>
	groupBy === 'project' ? item.projectName || 'Workspace' : item.kind

const kindDescription = (kind: ActivityKind, content: ReturnType<typeof useIntlayer<'inbox'>>): string => {
	if (kind === 'interview') return content.interview.value
	if (kind === 'handoff') return content.handoff.value
	if (kind === 'feedback') return content.feedback.value
	return content.check.value
}

const InboxPage = () => {
	const content = useIntlayer('inbox')
	const container = useContainer()
	const [groupBy, setGroupBy] = createSignal<GroupBy>('project')
	const [read, setRead] = createSignal<ReadonlySet<string>>(readIds())
	const [snapshot, send] = useActor(
		inboxMachine.provide({
			actors: {
				load: fromPromise(() =>
					container.inbox === undefined
						? Promise.resolve({ success: true as const, data: [] })
						: container.inbox.list(),
				),
			},
		}),
	)
	const now = () => new Date()
	const items = () => snapshot().context.items ?? []
	const isUnread = (item: InboxItem) => item.unread && !read().has(item.id)
	const groups = () => {
		const map = new Map<string, InboxItem[]>()
		for (const item of items()) {
			const key = groupKey(item, groupBy())
			map.set(key, [...(map.get(key) ?? []), item])
		}
		return [...map.entries()]
	}
	const markAll = () => {
		markAllRead(items())
		setRead(new Set([...read(), ...items().map(item => item.id)]))
	}
	const markOne = (item: InboxItem) => {
		markRead([item.id])
		setRead(new Set([...read(), item.id]))
	}

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={content.title.value}
				actions={
					<>
						<div class='bg-dim flex h-7 items-center'>
							<For each={['project', 'kind'] as const}>
								{mode => (
									<button
										type='button'
										aria-pressed={groupBy() === mode ? 'true' : 'false'}
										class='text-muted aria-pressed:bg-canvas aria-pressed:text-fg h-full px-2 text-[13px]'
										onClick={() => setGroupBy(mode)}
									>
										{mode === 'project' ? content.byProject.value : content.byKind.value}
									</button>
								)}
							</For>
						</div>
						<button
							type='button'
							class='border-line text-fg hover:bg-dim inline-flex h-7.5 items-center gap-1.5 border px-2.5 text-[13px]'
							onClick={markAll}
						>
							{content.markAllRead.value}
						</button>
					</>
				}
			/>
			<div class='h-full overflow-y-auto'>
				<div class='mx-auto flex w-full max-w-220 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16'>
					<Show when={snapshot().matches('failed')}>
						<LoadError class='mt-5' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
					</Show>
					<Show when={!snapshot().matches('loading')} fallback={<RowSkeleton class='pt-5' rows={4} />}>
						<Show
							when={items().length > 0}
							fallback={
								<div class='border-line mt-5 border-y py-6'>
									<h2 class='text-fg text-[15px] font-medium'>{content.whatLandsHere.value}</h2>
									<ul class='pt-2'>
										<For each={KIND_ORDER}>
											{kind => (
												<li class='text-muted flex items-center gap-3 py-1 text-xs'>
													<KindLabel kind={kind} />
													{kindDescription(kind, content)}
												</li>
											)}
										</For>
									</ul>
									<p class='text-muted pt-2 text-[13px]'>{content.emptyDetail.value}</p>
								</div>
							}
						>
							<For each={groups()}>
								{([name, group]) => (
									<section class='pt-4'>
										<div class='flex items-center gap-2 pb-1'>
											<h2 class='text-fg text-[13px] font-medium'>{name}</h2>
											<span class='text-muted font-mono text-[11px]'>{String(group.length)}</span>
											<span class='bg-line h-px flex-1' />
										</div>
										<ul>
											<For each={group}>
												{item => (
													<li class='border-line flex h-12 items-center gap-3 border-b'>
														<span
															class={`size-1.5 shrink-0 rounded-full ${isUnread(item) ? 'bg-blue' : ''}`}
															role={isUnread(item) ? 'img' : undefined}
															aria-label={isUnread(item) ? content.unread.value : undefined}
														/>
														<KindLabel kind={item.kind} class='h-5' />
														<Show
															when={item.href}
															fallback={
																<span class='flex min-w-0 flex-1 flex-col'>
																	<span class='text-fg truncate text-[13px]'>
																		{item.title} · {item.projectName}
																	</span>
																	<Show when={item.preview}>
																		<span class='text-muted truncate text-xs'>{item.preview}</span>
																	</Show>
																</span>
															}
														>
															{href => (
																<a href={href()} class='flex min-w-0 flex-1 flex-col' onClick={() => markOne(item)}>
																	<span class='text-fg truncate text-[13px]'>
																		{item.title} · {item.projectName}
																	</span>
																	<Show when={item.preview}>
																		<span class='text-muted truncate text-xs'>{item.preview}</span>
																	</Show>
																</a>
															)}
														</Show>
														<time class='text-muted shrink-0 font-mono text-[11px]' datetime={item.at.toISOString()}>
															{formatAge(item.at, now())}
														</time>
													</li>
												)}
											</For>
										</ul>
									</section>
								)}
							</For>
						</Show>
					</Show>
					<div class='border-line mt-8 flex items-center gap-4 border-t pt-3'>
						<Hint keys='j k' label={content.hints.move.value} />
						<Hint keys='enter' label={content.hints.open.value} />
						<Hint keys='e' label={content.hints.read.value} />
					</div>
				</div>
			</div>
		</div>
	)
}

export { InboxPage }
