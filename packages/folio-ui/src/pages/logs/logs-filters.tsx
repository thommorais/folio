import { useParams } from '@tanstack/react-router'
import { DropdownMenu } from '@journ/bloom/dropdown-menu'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { usePlans } from '@thom/folio-ui/app/use-plans'
import {
	FILTER_KEY,
	FilterBar,
	FilterCheckboxItem,
	FilterMenuItem,
	type ActiveFilter,
} from '@thom/folio-ui/components/list/filter-bar'
import { SortMenu } from '@thom/folio-ui/components/list/sort-menu'
import { LOG_SORT_FIELDS, type LogSortField } from '@thom/folio-domain/core/ports/sort'
import { Status } from '@thom/folio-domain/lib/async-status'
import { logsFilters, useListFilters } from '@thom/folio-ui/routing/list-filters'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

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
						<DropdownMenu.Item disabled>No tickets found</DropdownMenu.Item>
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
						<DropdownMenu.Item disabled>No plans found</DropdownMenu.Item>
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
