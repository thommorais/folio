import { useParams } from '@tanstack/react-router';
import { useIssues } from '_/app/use-issues';
import { IssueLine } from '_/components/issue/issue-line';
import { DEFAULT_ISSUE_STATUSES, ISSUE_KIND, type Issue } from '_/core/domain/issue';
import { isTopLevel } from '_/core/domain/top-level';
import { Status } from '_/lib/async-status';
import { useListFilters, workFilters } from '_/routing/list-filters';
import { useScope } from '_/routing/use-scope';
import { Handoffs } from './handoffs';
import { LastLog } from './last-log';
import { Section, type WorkItem } from './section';
import { WorkFilters } from './work-filters';
import { useProjectRef } from '_/routing/use-project-ref'

type Scope = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

const issueItem = (scope: Scope, issue: Issue): WorkItem => ({
	id: issue.id,
	to: '/$client/$domain/$slug/tickets/$ticket',
	params: { ...scope, ticket: issue.slug },
	line: <IssueLine issue={issue} />,
	changedAt: issue.updatedAt.getTime(),
})

const Work = () => {
	const { slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/work' })
	const { client, domain } = useScope()
	const [search] = useListFilters(workFilters)

	const scope: Scope = { client, domain, slug }
	const term = search.q

	const filtered =
		term !== undefined ||
		search.statuses !== undefined ||
		search.priority !== undefined ||
		search.tags !== undefined

	const tickets = useIssues(useProjectRef(slug), {
		kind: ISSUE_KIND.TICKET,
		search: term,
		status: search.statuses ?? DEFAULT_ISSUE_STATUSES,
		priority: search.priority,
		tags: search.tags,
		sort: search.sort,
	})

	return (
		<div className='space-y-4'>
			<WorkFilters />

			<LastLog scope={scope} />

			<Handoffs scope={scope} />

			<Section
				title='Tickets'
				items={tickets.status === Status.Ready ? tickets.issues.filter(isTopLevel).map(issue => issueItem(scope, issue)) : undefined}
				message={tickets.status === Status.Failed ? tickets.message : undefined}
				emptyLabel='tickets'
				command={`folio ticket create "<title>" -p ${slug}`}
				filtered={filtered}
				to='/$client/$domain/$slug/tickets'
				params={scope}
			/>
		</div>
	)
}

export { Work };
