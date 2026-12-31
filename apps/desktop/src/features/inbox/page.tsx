import { useShell } from '_/components/shell/shell-context'
import { formatAge } from '@thom/desktop-core/domain/age'
import type { ActivityKind, InboxItem } from '@thom/desktop-core/domain/activity'
import { onSettled, createEffect, createMemo, createSignal, For, Show } from 'solid-js'
import { useNavigate } from '@solidjs/router'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { KindLabel } from '_/components/records/kind'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { createHighlight } from '_/components/ui/highlight'
import { Hint } from '_/components/ui/keycap'
import { modalOpen } from '_/components/ui/modal'
import { OptionSwitch } from '_/components/ui/option-switch'
import { PageHeader } from '_/features/project/page-header'

type GroupBy = 'project' | 'kind'

const KIND_ORDER: readonly ActivityKind[] = ['interview', 'handoff', 'feedback', 'verify', 'flag']

const groupKey = (item: InboxItem, groupBy: GroupBy): string =>
	groupBy === 'project' ? item.projectName || 'Workspace' : item.kind

const kindDescription = (kind: ActivityKind, content: ReturnType<typeof useIntlayer<'inbox'>>): string => {
	if (kind === 'interview') return content.interview.value
	if (kind === 'handoff') return content.handoff.value
	if (kind === 'feedback') return content.feedback.value
	if (kind === 'flag') return content.flag.value
	return content.check.value
}

const InboxPage = () => {
	const content = useIntlayer('inbox')
	const { clock } = useContainer()
	const { inbox } = useShell()
	onSettled(inbox.refresh)
	const [groupBy, setGroupBy] = createSignal<GroupBy>('project')
	const [selectedId, setSelectedId] = createSignal<string>()
	const navigate = useNavigate()
	const { items } = inbox
	const arrived = createHighlight(() => (inbox.loaded() ? items().map(item => item.id) : undefined))
	const groups = createMemo(() => {
		const map = new Map<string, InboxItem[]>()
		for (const item of items()) {
			const key = groupKey(item, groupBy())
			const group = map.get(key)
			if (group) group.push(item)
			else map.set(key, [item])
		}
		return [...map.entries()]
	})
	const ordered = () => groups().flatMap(([, groupItems]) => groupItems)
	createEffect(
		() => ordered().map(item => item.id),
		ids => {
			setSelectedId(current => (current !== undefined && ids.includes(current) ? current : ids[0]))
		},
	)
	onSettled(() => {
		const onKey = (event: KeyboardEvent) => {
			if (modalOpen()) return
			if (event.metaKey || event.ctrlKey || event.altKey) return
			const target = event.target
			if (
				target instanceof HTMLElement &&
				(target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))
			) {
				return
			}
			const list = ordered()
			if (list.length === 0) return
			const index = list.findIndex(item => item.id === selectedId())
			if (event.key === 'j' || event.key === 'k') {
				event.preventDefault()
				const next = index < 0 ? 0 : Math.min(Math.max(index + (event.key === 'j' ? 1 : -1), 0), list.length - 1)
				setSelectedId(list[next]?.id)
				return
			}
			const item = index < 0 ? undefined : list[index]
			if (event.key === 'Enter' && item?.href !== undefined) {
				event.preventDefault()
				navigate(item.href)
				return
			}
			if (event.key === 'e' && item !== undefined && item.unread) {
				event.preventDefault()
				inbox.markRead([item.id])
			}
		}
		window.addEventListener('keydown', onKey)
		return () => window.removeEventListener('keydown', onKey)
	})
	const markAll = () => inbox.markRead(inbox.unread().map(item => item.id))

	return (
		<div class='flex h-full flex-col'>
			<PageHeader
				title={content.title.value}
				actions={
					<>
						<OptionSwitch
							options={[
								{ value: 'project', label: content.byProject.value },
								{ value: 'kind', label: content.byKind.value },
							]}
							value={groupBy()}
							onChange={setGroupBy}
						/>
						<button
							type='button'
							class='border-edge bg-raised text-fg hover:bg-dim inline-flex h-7.5 items-center gap-1.5 rounded-[5px] border px-2.5 text-[13px]'
							onClick={markAll}
						>
							{content.markAllRead.value}
						</button>
					</>
				}
			/>
			<div class='h-full overflow-y-auto'>
				<div class='mx-auto flex w-full max-w-220 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16'>
					<Show when={inbox.readFailed()}>
						<p role='alert' class='text-red mt-5 text-xs'>
							{content.readFailed.value}
						</p>
					</Show>
					<Show when={inbox.failed()}>
						<LoadError class='mt-5' message={content.loadFailed.value} onRetry={inbox.refresh} />
					</Show>
					<Show when={!inbox.loading()} fallback={<RowSkeleton class='pt-5' rows={4} />}>
						<Show
							when={items().length > 0}
							fallback={
								<div class='border-line mt-5 border-y py-6'>
									<h2 class='text-strong text-[15px] font-semibold'>{content.whatLandsHere.value}</h2>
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
							<For each={groups()} keyed={group => group[0]}>
								{group => (
									<section class='pt-4'>
										<div class='flex items-center gap-2 px-3 pb-1.5'>
											<h2 class='text-strong text-[13px] font-medium'>{group()[0]}</h2>
											<span class='text-muted font-mono text-[11px]'>{String(group()[1].length)}</span>
											<span class='bg-line h-px flex-1' />
										</div>
										<ul>
											<For each={group()[1]} keyed={item => item.id}>
												{item => (
													<li
														data-highlight={arrived(item().id) ? 'arrive' : undefined}
														data-selected={selectedId() === item().id ? 'true' : undefined}
														class={`border-line flex h-13 items-center gap-3 border-b px-3 ${selectedId() === item().id ? 'bg-dim/60' : ''}`}
														onClick={() => setSelectedId(item().id)}
													>
														<span
															class={`size-1.5 shrink-0 rounded-full ${item().unread ? 'bg-blue' : ''}`}
															role={item().unread ? 'img' : undefined}
															aria-label={item().unread ? content.unread.value : undefined}
														/>
														<KindLabel kind={item().kind} class='h-5' />
														<Show
															when={item().href}
															fallback={
																<span class='flex min-w-0 flex-1 flex-col'>
																	<span class='text-fg truncate text-[13px]'>
																		{item().title} · {item().projectName}
																	</span>
																	<Show when={item().preview}>
																		<span class='text-muted truncate text-xs'>{item().preview}</span>
																	</Show>
																</span>
															}
														>
															{href => (
																<a
																	href={href()}
																	class='flex min-w-0 flex-1 flex-col'
																	onClick={() => inbox.markRead([item().id])}
																>
																	<span class='text-fg truncate text-[13px]'>
																		{item().title} · {item().projectName}
																	</span>
																	<Show when={item().preview}>
																		<span class='text-muted truncate text-xs'>{item().preview}</span>
																	</Show>
																</a>
															)}
														</Show>
														<time class='text-muted shrink-0 font-mono text-[11px]' datetime={item().at.toISOString()}>
															{formatAge(item().at, clock.now())}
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
