import { durationOf } from '@thom/desktop-core/domain/session'
import { useParams } from '@solidjs/router'
import { createEffect, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { err, ok } from '@thom/safe-return'
import { useActor } from '_/app/actor/use-actor'
import { type Container, useContainer } from '_/app/container'
import { useDataRefresh } from '_/app/refresh'
import { sessionPath } from '_/app/route-paths'
import { Gone } from '_/components/states/gone'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { SelectHint } from '_/components/states/select-hint'
import { SessionView } from './detail'
import { sessionsMachine, type Target } from './sessions.machine'

const load = async (container: Container, target: Target) => {
	const sessions = await container.sessions.list(target.project)
	if (!sessions.success) return err(sessions.error)
	if (target.session === undefined) return ok({ sessions: sessions.data, detail: undefined })
	const detail = await container.sessions.get(target.project, target.session)
	if (!detail.success && detail.error !== 'not-found') return err(detail.error)
	return ok({ sessions: sessions.data, detail: detail.success ? detail.data : undefined })
}

const SessionsPage = () => {
	const content = useIntlayer('sessions')
	const params = useParams<{ readonly project: string; readonly session?: string }>()
	const container = useContainer()
	const [snapshot, send] = useActor(
		sessionsMachine.provide({
			actors: {
				load: fromPromise(({ input }: { input: Target | undefined }) =>
					input ? load(container, input) : Promise.reject(new Error('no project')),
				),
			},
		}),
	)
	createEffect(
		() => ({ project: params.project, session: params.session }),
		target => send({ type: 'LOAD', ...target }),
	)
	useDataRefresh(() => send({ type: 'RETRY' }))

	const sessions = () => snapshot().context.data?.sessions ?? []
	const detail = () => {
		const found = snapshot().context.data?.detail
		return found && [found.session.sourceId, found.session.id].includes(params.session ?? '') ? found : undefined
	}
	const loading = () => snapshot().matches('loading') && snapshot().context.data === undefined
	const failed = () => snapshot().matches('failed')
	const now = () => new Date()

	return (
		<div class='flex h-full'>
			<section class='bg-panel border-line flex h-full w-105 shrink-0 flex-col border-r'>
				<header
					data-tauri-drag-region
					class='border-line flex h-12 shrink-0 items-center border-b pr-3 pl-[calc(var(--shell-inset,0px)+1rem)]'
				>
					<h1 class='text-strong text-[15px] font-semibold'>{content.title.value}</h1>
				</header>
				<div class='min-h-0 flex-1 overflow-y-auto'>
					<Show when={!loading()} fallback={<RowSkeleton class='p-3' />}>
						<Show when={failed()}>
							<LoadError class='m-3' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
						</Show>
						<ul>
							<For
								each={sessions()}
								fallback={
									<li class='flex flex-col items-center gap-2 px-8 py-10 text-center'>
										<span class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</span>
										<p class='text-muted max-w-64 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
										<code class='bg-dim text-muted mt-1 px-2 py-1 font-mono text-[12px]'>
											{content.emptyHint.value}
										</code>
									</li>
								}
							>
								{session => (
									<li class={`border-line border-b ${detail()?.session.id === session.id ? 'bg-dim' : ''}`}>
										<a href={sessionPath(params.project, session.sourceId)} class='flex flex-col gap-1 px-3 py-2.5'>
											<span class='flex items-center gap-2'>
												<Show when={session.status === 'live'}>
													<span
														role='img'
														aria-label={content.live.value}
														class='bg-fg size-1.5 shrink-0 rounded-full'
													/>
												</Show>
												<span class='text-fg min-w-0 flex-1 truncate text-[13px] font-medium'>{session.title}</span>
												<span class='border-edge text-faint shrink-0 border px-1 font-mono text-[11px] whitespace-nowrap'>
													{content.capture[session.capture].value}
												</span>
												<span class='text-faint font-mono text-[11px]'>
													{durationOf(session.startedAt, session.endedAt, now())}
												</span>
											</span>
											<span class='text-faint flex gap-2 font-mono text-[11px]'>
												<span>{session.agent}</span>
												<span class='min-w-0 truncate'>{session.ticket ?? content.noTicket.value}</span>
												<span class='min-w-0 truncate'>{session.branch}</span>
												<span class='ms-auto shrink-0'>{session.startedAt.toLocaleDateString()}</span>
												<span class='shrink-0'>{content.events({ count: String(session.eventCount) }).value}</span>
											</span>
										</a>
									</li>
								)}
							</For>
						</ul>
					</Show>
				</div>
			</section>
			<Show when={!failed()}>
				<Show
					keyed
					when={detail()?.session.id}
					fallback={
						<Show when={params.session} fallback={<SelectHint text={content.selectOne.value} />}>
							<Show when={snapshot().matches('ready')} fallback={<RowSkeleton class='m-6 flex-1' rows={6} />}>
								<Gone
									title={content.goneTitle.value}
									detail={content.goneDetail.value}
									backLabel={content.title.value}
									backHref={sessionPath(params.project)}
								/>
							</Show>
						</Show>
					}
				>
					<Show when={detail()}>
						{found => (
							<SessionView
								project={params.project}
								detail={found()}
								now={now()}
								onChanged={() => send({ type: 'LOAD', project: params.project, session: params.session })}
							/>
						)}
					</Show>
				</Show>
			</Show>
		</div>
	)
}

export { SessionsPage }
