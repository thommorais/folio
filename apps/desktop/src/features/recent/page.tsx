import { formatAge } from '@thom/desktop-core/domain/age'
import type { RecentRecord } from '@thom/desktop-core/domain/activity'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { docPath, journalEntryPath, projectPath, ticketPath } from '_/app/route-paths'
import { GitBranch } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { KindLabel } from '_/components/records/kind'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { PageHeader, PageScroll } from '_/features/project/page-header'
import { recentMachine } from './recent.machine'

const hrefOf = (record: RecentRecord): string | undefined => {
	if (record.projectSlug === undefined) return undefined
	if (record.kind === 'doc' && record.slug !== undefined) return docPath(record.projectSlug, record.slug)
	if (record.kind === 'journal' && record.slug !== undefined) {
		return journalEntryPath(record.projectSlug, record.slug)
	}
	if (record.ticketSlug !== undefined) return ticketPath(record.projectSlug, record.ticketSlug)
	return projectPath(record.projectSlug)
}

const RecentPage = () => {
	const content = useIntlayer('recent')
	const { entries } = useContainer()
	const [snapshot, send] = useActor(
		recentMachine.provide({
			actors: {
				load: fromPromise(() => entries.recent(30)),
			},
		}),
	)
	const records = () => snapshot().context.records ?? []
	const now = () => new Date()
	useDataRefresh(() => send({ type: 'RETRY' }))

	return (
		<div class='flex h-full flex-col'>
			<PageHeader title={content.title.value} hint={content.hint.value} />
			<PageScroll class='max-w-215 pt-2'>
				<Show when={snapshot().matches('failed')}>
					<LoadError class='mt-3' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show when={!snapshot().matches('loading')} fallback={<RowSkeleton class='pt-4' rows={5} />}>
					<ul>
						<For each={records()} fallback={<li class='text-muted py-4 text-[13px]'>{content.empty.value}</li>}>
							{record => (
								<li class='border-line flex items-start gap-3 border-b py-2.5'>
									<time class='text-faint w-10 shrink-0 font-mono text-[11px]/5' datetime={record.at.toISOString()}>
										{formatAge(record.at, now())}
									</time>
									<KindLabel kind={record.kind} class='h-5' />
									<div class='flex min-w-0 flex-1 flex-col gap-1'>
										<Show when={hrefOf(record)} fallback={<span class='text-fg text-[13px]/5'>{record.headline}</span>}>
											{href => (
												<a href={href()} class='text-fg text-[13px]/5 hover:underline'>
													{record.headline}
												</a>
											)}
										</Show>
										<span class='text-muted flex items-center gap-2 text-xs'>
											<span>
												{record.ticketTitle ? `${record.projectName} › ${record.ticketTitle}` : record.projectName}
											</span>
											<Show when={record.branch}>
												{branch => (
													<span class='flex items-center gap-1 font-mono text-[11px]'>
														<Icon svg={GitBranch} class='size-3' />
														{branch()}
													</span>
												)}
											</Show>
										</span>
									</div>
								</li>
							)}
						</For>
					</ul>
				</Show>
			</PageScroll>
		</div>
	)
}

export { RecentPage }
