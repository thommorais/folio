import { relativeDay } from '@thom/desktop-core/domain/age'
import { type Entry, groupEntriesByDay } from '@thom/desktop-core/domain/entry'
import { For, Show } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { GitBranch } from '_/assets/phosphor'
import { Icon } from '_/components/icon'
import { KindLabel } from '_/components/records/kind'

const timeOf = (date: Date) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' }).format(date)

const dayOf = (date: Date) =>
	new Intl.DateTimeFormat('en-GB', { weekday: 'short', day: 'numeric', month: 'short' }).format(date)

const ActivityFeed = (props: { readonly entries: readonly Entry[]; readonly now: Date }) => {
	const content = useIntlayer('tickets')
	const dayLabel = (date: Date) => {
		const relative = relativeDay(date, props.now)
		return relative === 'today' ? content.today.value : relative === 'yesterday' ? content.yesterday.value : dayOf(date)
	}

	return (
		<Show when={props.entries.length > 0} fallback={<p class='text-muted text-[13px]'>{content.noActivity.value}</p>}>
			<div>
				<For each={groupEntriesByDay(props.entries)}>
					{day => (
						<section>
							<div class='flex items-center gap-3 pt-4 pb-2'>
								<h3 class='text-strong text-xs font-medium'>{dayLabel(day.date)}</h3>
								<span class='bg-line h-px flex-1' />
							</div>
							<ul>
								<For each={day.entries}>
									{entry => (
										<li class='border-line flex gap-3 border-b py-2.5'>
											<time
												class='text-faint w-10 shrink-0 font-mono text-[11px]/5'
												datetime={entry.createdAt.toISOString()}
											>
												{timeOf(entry.createdAt)}
											</time>
											<KindLabel kind={entry.kind} class='h-5' />
											<div class='flex min-w-0 flex-1 flex-col gap-1'>
												<p class='text-fg text-[13px]/5 whitespace-pre-wrap select-text'>
													{entry.title ? `${entry.title}\n${entry.body}` : entry.body}
												</p>
												<Show when={entry.branch}>
													<span class='text-muted flex items-center gap-1 font-mono text-[11px]'>
														<Icon svg={GitBranch} class='size-3' />
														{entry.branch}
													</span>
												</Show>
											</div>
										</li>
									)}
								</For>
							</ul>
						</section>
					)}
				</For>
			</div>
		</Show>
	)
}

export { ActivityFeed }
