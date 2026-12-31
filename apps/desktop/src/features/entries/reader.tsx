import type { Entry } from '@thom/desktop-core/domain/entry'
import { entryHeadline } from '@thom/desktop-core/domain/entry'
import { formatAge } from '@thom/desktop-core/domain/age'
import type { JSX } from '@solidjs/web'
import { For, Show } from 'solid-js'
import { CaretRight as ChevronRight } from '_/assets/phosphor'
import { Markdown } from '_/components/markdown/markdown'
import { Icon } from '_/components/icon'
import { stamp } from '_/components/records/audit'
import { outlineOf } from '_/features/docs/outline'
import { useIntlayer } from 'solid-intlayer'

type EntryReaderProps = {
	readonly entry: Entry
	readonly kindLabel: string
	readonly backHref: string
	readonly backLabel: string
	readonly cli?: string
	readonly actions?: JSX.Element
	readonly onThisPage: string
	readonly updated: (age: string) => string
	readonly underTicket: (id: string) => string
	readonly now: Date
}

const EntryReader = (props: EntryReaderProps) => {
	const outline = () => outlineOf(props.entry.body)
	const records = useIntlayer('records')

	return (
		<div class='relative h-full overflow-y-auto'>
			<div class='border-line flex h-11 shrink-0 items-center gap-1.5 border-b pr-3 pl-[calc(var(--shell-inset,0px)+1.5rem)]'>
				<a href={props.backHref} class='text-muted hover:text-fg text-[13px]'>
					{props.backLabel}
				</a>
				<Icon svg={ChevronRight} class='text-faint size-3 shrink-0' />
				<span class='text-fg truncate text-[13px]'>{props.entry.title || entryHeadline(props.entry)}</span>
				<span class='flex-1' />
				<Show when={props.actions}>{props.actions}</Show>
			</div>
			<div class='mx-auto grid w-full max-w-260 grid-cols-1 items-start gap-10 px-[max(1.5rem,var(--shell-inset,0px))] py-8 xl:grid-cols-[minmax(0,1fr)_11rem]'>
				<article class='max-w-184 min-w-0'>
					<h1 class='text-strong text-[26px]/8 font-semibold text-pretty'>
						{props.entry.title || entryHeadline(props.entry)}
					</h1>
					<div class='text-muted flex flex-wrap items-center gap-2 pt-3 font-mono text-xs'>
						<Show when={props.entry.slug}>{slug => <span class='border-edge border px-1 py-0.5'>{slug()}</span>}</Show>
						<span>{props.kindLabel}</span>
						<Show when={props.entry.createdBy}>
							{author => (
								<>
									<span>·</span>
									<span>{author()}</span>
								</>
							)}
						</Show>
						<span>·</span>
						<time datetime={props.entry.updatedAt.toISOString()}>
							{props.updated(formatAge(props.entry.updatedAt, props.now))}
						</time>
						<Show when={props.entry.updatedBy}>
							{actor => <span>{records.byActor({ actor: actor() }).value}</span>}
						</Show>
						<Show when={props.entry.archived}>
							<span
								class='border-edge border px-1 py-0.5'
								title={[props.entry.archivedAt ? stamp(props.entry.archivedAt) : '', props.entry.archivedBy ?? '']
									.filter(Boolean)
									.join(' · ')}
							>
								{records.archivedTag.value}
							</span>
						</Show>
						<Show when={props.entry.tags.length > 0}>
							<span class='flex items-center gap-1'>
								{props.entry.tags.map(tag => (
									<span class='border-edge border px-1 py-0.5'>{tag}</span>
								))}
							</span>
						</Show>
					</div>
					<Show when={props.entry.body.trim() !== ''} fallback={<p class='text-muted pt-5 text-sm'>No body.</p>}>
						<Markdown source={props.entry.body} class='max-w-none pt-5 text-[15px]/[1.7]' />
					</Show>
					<Show when={props.cli}>
						{cli => (
							<div class='border-line mt-8 flex flex-col gap-1 border-t pt-4'>
								<Show when={props.entry.ticketId}>
									{ticket => <span class='text-faint font-mono text-xs'>{props.underTicket(ticket())}</span>}
								</Show>
								<span class='text-faint font-mono text-xs'>{cli()}</span>
							</div>
						)}
					</Show>
				</article>
				<aside class='text-muted sticky top-0 hidden py-8 text-xs xl:block'>
					<h2 class='text-muted pb-2 text-xs font-normal'>{props.onThisPage}</h2>
					<Show
						when={outline().length > 0}
						fallback={
							<p class='text-faint max-w-30 text-xs text-pretty'>No headings yet. Add ## to build an outline.</p>
						}
					>
						<ul class='flex flex-col gap-1.5'>
							<For each={outline()}>
								{heading => (
									<li style={{ 'padding-left': `${(heading.depth - 1) * 8}px` }}>
										<a href={`#${heading.id}`} class='hover:text-fg block truncate'>
											{heading.text}
										</a>
									</li>
								)}
							</For>
						</ul>
					</Show>
				</aside>
			</div>
		</div>
	)
}

export { EntryReader }
