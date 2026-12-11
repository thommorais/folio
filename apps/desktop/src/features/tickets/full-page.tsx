import { isTerminal } from '@thom/desktop-core/domain/ticket'
import { useParams } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { ChevronRight } from 'lucide-static'
import { createEffect, For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { fromPromise } from 'xstate'
import { useActor } from '_/app/actor/use-actor'
import { useDataRefresh } from '_/app/refresh'
import { useContainer } from '_/app/container'
import { projectPath, ticketPath } from '_/app/route-paths'
import { Icon } from '_/components/icon'
import { Markdown } from '_/components/markdown/markdown'
import { PriorityChip } from '_/components/records/priority'
import { StatusBadge } from '_/components/records/status'
import { WayfinderChip } from '_/components/records/wayfinder'
import { useShell } from '_/components/shell/shell-context'
import { TagChip } from '_/components/ui/tag-chip'
import { Gone } from '_/components/states/gone'
import { LoadError } from '_/components/states/load-error'
import { RowSkeleton } from '_/components/states/row-skeleton'
import { fullPageMachine } from './full-page.machine'

const dueOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' }).format(date)

const Row = (props: { readonly label: string; readonly children: JSX.Element }) => (
	<div class='border-line grid grid-cols-[6rem_minmax(0,1fr)] items-start gap-2 border-b py-1.5'>
		<span class='text-muted text-[12px]'>{props.label}</span>
		<span class='flex min-w-0 flex-wrap items-center gap-1.5 text-[13px]'>{props.children}</span>
	</div>
)

const TicketFullPage = () => {
	const content = useIntlayer('ticket-full')
	const params = useParams<{ readonly project: string; readonly ticket: string }>()
	const shell = useShell()
	const { entries, tickets } = useContainer()
	const [snapshot, send] = useActor(
		fullPageMachine.provide({
			actors: {
				load: fromPromise(async ({ input }: { input: { project: string; ticket: string } }) => {
					const [ticket, listed, all] = await Promise.all([
						tickets.get(input.project, input.ticket),
						entries.forTicket(input.project, input.ticket),
						tickets.list(input.project, { includeArchived: true }),
					])
					if (!ticket.success) return ticket
					if (!listed.success || !all.success) return { success: false as const, error: 'unavailable' }
					return { success: true as const, data: { ticket: ticket.data, entries: listed.data, tickets: all.data } }
				}),
			},
		}),
	)

	useDataRefresh(() => send({ type: 'RETRY' }))
	createEffect(
		() => [params.project, params.ticket] as const,
		([project, ticket]) => send({ type: 'LOAD', project, ticket }),
	)

	const data = () => snapshot().context.data
	const ticket = () => data()?.ticket
	const parent = () => {
		const current = ticket()
		return current?.parentId === undefined ? undefined : data()?.tickets.find(item => item.id === current.parentId)
	}
	const blockers = () => {
		const current = ticket()
		return current === undefined ? [] : (data()?.tickets ?? []).filter(item => current.dependsOn.includes(item.id))
	}
	const projectName = () => shell.projects().find(project => project.slug === params.project)?.name ?? params.project

	return (
		<div class='flex h-full flex-col'>
			<div class='border-line flex h-12 shrink-0 items-center gap-1.5 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
				<a href={projectPath(params.project, 'tickets')} class='text-muted hover:text-fg text-[13px]'>
					{content.backToTickets.value}
				</a>
				<Icon svg={ChevronRight} class='text-faint size-3' />
				<a href={projectPath(params.project)} class='text-muted hover:text-fg text-[13px]'>
					{projectName()}
				</a>
				<Icon svg={ChevronRight} class='text-faint size-3' />
				<span class='text-fg min-w-0 truncate text-[13px]'>{ticket()?.title ?? params.ticket}</span>
				<span class='flex-1' />
				<span class='border-line text-muted border px-1.5 py-0.5 font-mono text-[10px]'>{content.readOnly.value}</span>
				<a
					href={ticketPath(params.project, params.ticket)}
					class='border-line text-fg hover:bg-dim inline-flex h-7 items-center border px-2 text-[12px]'
				>
					{content.openInList.value}
				</a>
			</div>
			<Show when={!snapshot().matches('loading')} fallback={<RowSkeleton class='p-6' rows={6} />}>
				<Show when={snapshot().matches('failed')}>
					<LoadError class='m-6' message={content.loadFailed.value} onRetry={() => send({ type: 'RETRY' })} />
				</Show>
				<Show when={ticket()}>
					{current => (
						<div class='h-full overflow-y-auto'>
							<div class='mx-auto grid w-full max-w-240 grid-cols-1 gap-10 px-[max(1.5rem,var(--shell-inset,0px))] py-8 xl:grid-cols-[minmax(0,1fr)_17rem]'>
								<article class='min-w-0'>
									<h1 class='text-fg text-[24px]/8 font-medium text-pretty'>{current().title}</h1>
									<div class='border-line bg-dim/30 mt-3 flex items-center gap-2 border px-3 py-1.5'>
										<span class='text-muted font-mono text-[10px]'>{content.note.value}</span>
										<span class={`flex-1 text-[13px] ${current().note ? 'text-fg' : 'text-muted'}`}>
											{current().note || content.noNote.value}
										</span>
									</div>
									<Show
										when={current().body.trim() !== ''}
										fallback={<p class='text-muted pt-4 text-[13px]'>{content.noBody.value}</p>}
									>
										<Markdown source={current().body} class='pt-4 text-[15px]/[1.7]' />
									</Show>
									<Show when={current().resolution}>
										{resolution => (
											<section class='border-line mt-6 border-t pt-3'>
												<h2 class='text-fg pb-1 text-[13px] font-medium'>{content.resolution.value}</h2>
												<p class='text-fg text-[13px] select-text'>{resolution()}</p>
											</section>
										)}
									</Show>
								</article>
								<aside class='text-muted' aria-label={content.properties.value}>
									<h2 class='text-muted pb-1 text-[11px]'>{content.properties.value}</h2>
									<div class='border-line border-t'>
										<Row label={content.status.value}>
											<StatusBadge status={current().status} />
										</Row>
										<Row label={content.priority.value}>
											<PriorityChip priority={current().priority} />
										</Row>
										<Row label={content.size.value}>
											<span class='font-mono text-[12px]'>{current().size ?? content.none.value}</span>
										</Row>
										<Row label={content.assignee.value}>
											<span>{current().assignee || content.unassigned.value}</span>
										</Row>
										<Row label={content.due.value}>
											<span class='font-mono text-[12px]'>
												{current().dueDate === undefined ? content.none.value : dueOf(current().dueDate!)}
											</span>
										</Row>
										<Row label={content.tags.value}>
											<For each={current().tags} fallback={<span>{content.none.value}</span>}>
												{tag => <TagChip>{tag}</TagChip>}
											</For>
										</Row>
										<Row label={content.wayfinder.value}>
											<Show when={current().wayfinder} fallback={<span>{content.none.value}</span>}>
												{kind => <WayfinderChip kind={kind()} />}
											</Show>
										</Row>
										<Row label={content.parent.value}>
											<Show when={parent()} fallback={<span>{content.none.value}</span>}>
												{link => (
													<a href={ticketPath(params.project, link().slug)} class='text-fg hover:underline'>
														{link().title}
													</a>
												)}
											</Show>
										</Row>
										<Row label={content.waitsOn.value}>
											<For each={blockers()} fallback={<span>{content.none.value}</span>}>
												{blocker => (
													<a href={ticketPath(params.project, blocker.slug)} class='text-fg hover:underline'>
														{blocker.title}
														<Show when={!isTerminal(blocker.status)}>
															<span class='text-muted font-mono text-[10px]'> · open</span>
														</Show>
													</a>
												)}
											</For>
										</Row>
									</div>
								</aside>
							</div>
						</div>
					)}
				</Show>
				<Show when={snapshot().matches('ready') && data() === undefined}>
					<Gone
						title={content.goneTitle.value}
						detail={content.goneDetail.value}
						backLabel={content.backToTickets.value}
						backHref={projectPath(params.project, 'tickets')}
					/>
				</Show>
			</Show>
		</div>
	)
}

export { TicketFullPage }
