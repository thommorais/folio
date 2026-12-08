import { entryHeadline } from '@thom/desktop-core/domain/entry'
import { useParams } from '@solidjs/router'
import { ChevronRight } from 'lucide-static'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { activityPath, logPath, ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { Markdown } from '_/components/markdown/markdown'
import { KindLabel } from '_/components/records/kind'
import { StatusGlyph } from '_/components/records/status'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { Gone } from '_/components/states/gone'
import { PageScroll } from '_/features/project/page-header'
import { useProjectData } from '_/features/project/use-project'

const timeOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', {
		day: 'numeric',
		month: 'short',
		year: 'numeric',
		hour: '2-digit',
		minute: '2-digit',
	}).format(date)

const LogPage = () => {
	const content = useIntlayer('log')
	const params = useParams<{ readonly project: string; readonly entry: string }>()
	const { snapshot, send } = useProjectData(() => params.project)
	const data = () => snapshot().context.data
	const entries = () => data()?.entries ?? []
	const entry = () => entries().find(item => item.id === params.entry || item.slug === params.entry)
	const ticket = () => {
		const current = entry()
		return current?.ticketId === undefined ? undefined : data()?.tickets.find(item => item.id === current.ticketId)
	}
	const siblings = () =>
		entries()
			.filter(item => item.ticketId === entry()?.ticketId)
			.sort((left, right) => right.createdAt.getTime() - left.createdAt.getTime())
	const index = () => siblings().findIndex(item => item.id === entry()?.id)
	const older = () => (index() < 0 ? undefined : siblings()[index() + 1])
	const newer = () => (index() <= 0 ? undefined : siblings()[index() - 1])

	return (
		<div class='flex h-full flex-col'>
			<div class='border-line flex h-12 shrink-0 items-center gap-1.5 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
				<a href={activityPath(params.project)} class='text-muted hover:text-fg text-[13px]'>
					{content.activity.value}
				</a>
				<Icon svg={ChevronRight} class='text-faint size-3' />
				<span class='text-fg text-[13px]'>{content.log.value}</span>
			</div>
			<Show when={!snapshot().matches('loading')} fallback={<RowSkeleton class='p-6' rows={6} />}>
				<Show when={snapshot().matches('failed')}>
					<LoadError class='m-6' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show when={entry()}>
					{current => (
						<PageScroll class='max-w-190 py-6'>
							<div class='flex items-center gap-3 pb-2'>
								<KindLabel kind={current().kind} class='h-5' />
								<span class='text-muted font-mono text-[11px]'>{timeOf(current().createdAt)}</span>
								<Show when={current().createdBy}>
									{author => (
										<span class='text-faint font-mono text-[11px]'>
											{content.author.value} {author()}
										</span>
									)}
								</Show>
							</div>
							<h1 class='text-fg text-[24px]/8 font-medium text-pretty'>{entryHeadline(current())}</h1>
							<Show when={ticket()}>
								{linked => (
									<a
										href={ticketPath(params.project, linked().slug)}
										class='border-line hover:bg-dim mt-4 flex items-center gap-2 border px-3 py-2'
									>
										<StatusGlyph status={linked().status} />
										<span class='text-fg min-w-0 flex-1 truncate text-[13px]'>{linked().title}</span>
										<span class='text-muted shrink-0 font-mono text-[11px]'>{content.openTicket.value}</span>
									</a>
								)}
							</Show>
							<Markdown source={current().body} class='pt-5 text-[15px]/[1.7]' />
							<div class='border-line mt-8 grid grid-cols-2 gap-4 border-t pt-3'>
								<For
									each={[
										{ label: content.older.value, target: older() },
										{ label: content.newer.value, target: newer() },
									]}
								>
									{item => (
										<div class='flex min-w-0 flex-col gap-0.5'>
											<span class='text-muted text-[12px]'>{item.label}</span>
											<Show
												when={item.target}
												fallback={<span class='text-faint text-[13px]'>{content.none.value}</span>}
											>
												{target => (
													<a
														href={logPath(params.project, target().id)}
														class='text-fg truncate text-[13px] hover:underline'
													>
														{entryHeadline(target())}
													</a>
												)}
											</Show>
										</div>
									)}
								</For>
							</div>
						</PageScroll>
					)}
				</Show>
				<Show when={snapshot().matches('ready') && entry() === undefined}>
					<Gone
						title={content.goneTitle.value}
						detail={content.goneDetail.value}
						backLabel={content.backToActivity.value}
						backHref={activityPath(params.project)}
					/>
				</Show>
			</Show>
		</div>
	)
}

export { LogPage }
