import { formatAge } from '@thom/desktop-core/domain/age'
import type { CheckRun } from '@thom/desktop-core/domain/check'
import { ShieldCheck } from 'lucide-static'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useContainer } from '_/app/container'
import { Icon } from '_/components/icon'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { PageHeader } from '_/features/project/page-header'
import { checksMachine } from './checks.machine'

const TONE: Record<CheckRun['status'], string> = {
	running: 'text-amber',
	passed: 'text-muted',
	failed: 'text-red',
	lost: 'text-faint',
}

const ChecksPage = () => {
	const content = useIntlayer('checks')
	const container = useContainer()
	const [snapshot, send] = useActor(
		checksMachine.provide({
			actors: {
				load: fromPromise(() =>
					container.checks === undefined
						? Promise.resolve({ success: false as const, error: 'unavailable' as const })
						: container.checks.list(),
				),
			},
		}),
	)
	const runs = () => snapshot().context.runs ?? []
	const now = () => new Date()

	return (
		<div class='flex h-full flex-col'>
			<PageHeader title={content.title.value} hint={content.hint.value} />
			<div class='h-full overflow-y-auto'>
				<div class='mx-auto flex w-full max-w-220 flex-col px-[max(1.5rem,var(--shell-inset,0px))] pb-16'>
					<Show when={snapshot().matches('failed')}>
						<Show
							when={snapshot().matches('failed') && container.checks !== undefined}
							fallback={
								<div class='flex flex-col items-start gap-2 pt-10'>
									<Icon svg={ShieldCheck} class='text-muted size-5' />
									<h2 class='text-fg text-[15px] font-medium'>{content.emptyTitle.value}</h2>
									<p class='text-muted max-w-96 text-[13px] text-pretty'>{content.emptyDetail.value}</p>
								</div>
							}
						>
							<LoadError class='mt-5' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
						</Show>
					</Show>
					<Show
						when={!snapshot().matches('loading') && !snapshot().matches('failed')}
						fallback={<RowSkeleton class='pt-5' rows={4} />}
					>
						<Show when={runs().length > 0} fallback={<p class='text-muted pt-6 text-[13px]'>{content.noRuns.value}</p>}>
							<ul class='pt-4'>
								<For each={runs()}>
									{run => (
										<li class='border-line flex h-14 items-center gap-3 border-b'>
											<Icon svg={ShieldCheck} class={`size-4 shrink-0 ${TONE[run.status]}`} />
											<span class='flex min-w-0 flex-1 flex-col'>
												<span class='text-fg truncate text-[13px]'>{run.goal}</span>
												<span class='text-muted font-mono text-[11px]'>
													{run.repo} · {formatAge(run.startedAt, now())}
												</span>
											</span>
											<span class={`shrink-0 font-mono text-[11px] ${TONE[run.status]}`}>
												{content.statuses[run.status].value}
											</span>
										</li>
									)}
								</For>
							</ul>
						</Show>
					</Show>
				</div>
			</div>
		</div>
	)
}

export { ChecksPage }
