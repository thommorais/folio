import { Link, useParams } from '@tanstack/react-router'
import { useEntries } from '_/app/use-entries'
import { useIssues } from '_/app/use-issues'
import { usePlans } from '_/app/use-plans'
import { EmptyState } from '_/components/empty-state'
import { LoadError } from '_/components/load-error'
import { MarkdownPreview } from '_/components/markdown/preview'
import { Flash } from '_/components/motion/flash'
import { StaggerItem } from '_/components/motion/stagger'
import { ENTRY_KIND } from '_/core/domain/entry'
import { logTarget } from '_/core/domain/log-target'
import { Status } from '_/lib/async-status'
import { logsFilters, useListFilters } from '_/routing/list-filters'
import { useProjectRef } from '_/routing/use-project-ref'
import { LogsFilters } from './logs-filters'

const dateTime = new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' })

const Logs = () => {
	const { client, domain, slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/logs/' })
	const ref = useProjectRef(slug)
	const [search] = useListFilters(logsFilters)
	const state = useEntries(ref, {
		kind: ENTRY_KIND.LOG,
		issueId: search.ticket,
		planId: search.plan,
		sort: search.sort,
	})
	const issues = useIssues(ref)
	const plans = usePlans(ref)

	const tickets = issues.status === Status.Ready ? issues.issues : []
	const planList = plans.status === Status.Ready ? plans.plans : []
	const filtered = search.q !== undefined || search.ticket !== undefined || search.plan !== undefined

	const list = (() => {
		if (state.status === Status.Loading) return null
		if (state.status === Status.Failed) return <LoadError message={state.message} />

		// The server search matches titles, and logs have none, so the body is searched here.
		const term = search.q?.toLowerCase()
		const entries =
			term === undefined ? state.entries : state.entries.filter(entry => entry.body.toLowerCase().includes(term))

		if (entries.length === 0) {
			if (filtered) return <p className='text-dim text-sm'>No logs match.</p>

			return <EmptyState message='No logs yet.' command={`folio worklog write "<what happened>" -p ${slug}`} />
		}

		return (
			<div className='border-border divide-border divide-y border'>
				{entries.map((entry, index) => {
					const target = logTarget(entry, tickets, planList)

					return (
						<StaggerItem key={entry.id} index={index}>
							<Link
								to='/$client/$domain/$slug/logs/$log'
								params={{ client, domain, slug, log: entry.id }}
								data-row
								className='hover:bg-accent/40 active:bg-accent/60 relative block space-y-2 px-4 py-4 transition-colors'
							>
								<Flash on={entry.updatedAt.getTime()} />
								<MarkdownPreview className='line-clamp-3 text-sm'>{entry.body}</MarkdownPreview>
								<p className='text-dimmer flex flex-wrap gap-x-2 text-xs'>
									<span className='tabular-nums'>{dateTime.format(entry.createdAt)}</span>
									{target !== undefined && (
										<>
											<span aria-hidden>·</span>
											<span>{target.title}</span>
										</>
									)}
									{entry.branch !== '' && (
										<>
											<span aria-hidden>·</span>
											<span className='font-mono'>{entry.branch}</span>
										</>
									)}
								</p>
							</Link>
						</StaggerItem>
					)
				})}
			</div>
		)
	})()

	return (
		<div className='space-y-4'>
			<LogsFilters />
			{list}
		</div>
	)
}

export { Logs }
