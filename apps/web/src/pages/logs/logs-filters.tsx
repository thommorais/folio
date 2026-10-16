import { useParams } from '@tanstack/react-router'
import { DropdownMenuItem } from '@thom/ui/dropdown-menu'
import { useIssues } from '_/app/use-issues'
import { usePlans } from '_/app/use-plans'
import {
	FILTER_KEY,
	FilterBar,
	FilterCheckboxItem,
	FilterMenuItem,
	type ActiveFilter,
} from '_/components/list/filter-bar'
import { SortMenu } from '_/components/list/sort-menu'
import { LOG_SORT_FIELDS, type LogSortField } from '_/core/ports/sort'
import { Status } from '_/lib/async-status'
import { logsFilters, useListFilters } from '_/routing/list-filters'
import { useProjectRef } from '_/routing/use-project-ref'

const SORT_LABELS: Record<LogSortField, string> = {
	created: 'Created',
	updated: 'Updated',
}

const LogsFilters = () => {
	const { slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/logs/' })
	const ref = useProjectRef(slug)
	const [search, setFilter] = useListFilters(logsFilters)
	const tickets = useIssues(ref)
	const plans = usePlans(ref)

	const ticketTitle = (id: string): string =>
		tickets.status === Status.Ready ? (tickets.issues.find(issue => issue.id === id)?.title ?? id) : id
	const planTitle = (id: string): string =>
		plans.status === Status.Ready ? (plans.plans.find(plan => plan.id === id)?.title ?? id) : id

	const chips: ActiveFilter[] = []

	if (search.ticket !== undefined) {
		chips.push({
			key: FILTER_KEY.TICKET,
			label: ticketTitle(search.ticket),
			onRemove: () => setFilter({ ticket: undefined }),
		})
	}
	if (search.plan !== undefined) {
		chips.push({ key: FILTER_KEY.PLAN, label: planTitle(search.plan), onRemove: () => setFilter({ plan: undefined }) })
	}

	return (
		<FilterBar
			placeholder='Search the logs...'
			term={search.q}
			onSearch={q => {
				setFilter({ q })
			}}
			chips={chips}
			trailing={
				<SortMenu
					fields={LOG_SORT_FIELDS}
					labels={SORT_LABELS}
					defaultLabel='Newest'
					sort={search.sort}
					onChange={sort => {
						setFilter({ sort })
					}}
				/>
			}
		>
			{/* A log belongs to one ticket or one plan, so picking one clears the other. */}
			<FilterMenuItem label='Ticket'>
				<div className='max-h-75 overflow-y-auto'>
					{tickets.status === Status.Ready && tickets.issues.length === 0 && (
						<DropdownMenuItem disabled>No tickets found</DropdownMenuItem>
					)}
					{tickets.status === Status.Ready &&
						tickets.issues.map(ticket => (
							<FilterCheckboxItem
								key={ticket.id}
								label={ticket.title}
								checked={search.ticket === ticket.id}
								onCheckedChange={() => {
									setFilter({ ticket: search.ticket === ticket.id ? undefined : ticket.id, plan: undefined })
								}}
							/>
						))}
				</div>
			</FilterMenuItem>

			<FilterMenuItem label='Plan'>
				<div className='max-h-75 overflow-y-auto'>
					{plans.status === Status.Ready && plans.plans.length === 0 && (
						<DropdownMenuItem disabled>No plans found</DropdownMenuItem>
					)}
					{plans.status === Status.Ready &&
						plans.plans.map(plan => (
							<FilterCheckboxItem
								key={plan.id}
								label={plan.title}
								checked={search.plan === plan.id}
								onCheckedChange={() => {
									setFilter({ plan: search.plan === plan.id ? undefined : plan.id, ticket: undefined })
								}}
							/>
						))}
				</div>
			</FilterMenuItem>
		</FilterBar>
	)
}

export { LogsFilters }
