import { useNavigate, useSearch } from '@tanstack/react-router';
import { defaultChip } from '_/components/list/default-chip';
import { ActiveFilter, chipPerValue, FILTER_KEY, FilterBar, FilterCheckboxItem, FilterMenuItem, toggle } from '_/components/list/filter-bar';
import { SortMenu } from '_/components/list/sort-menu';
import { ISSUE_STATUSES, PRIORITIES, type IssueStatus, type Priority } from '_/core/domain/issue';
import { TICKET_SORT_FIELDS, type IssueSortField, type Sort, type TicketSortField } from '_/core/ports/sort';
import { CONTEXT_TAGS, KIND_TAGS } from '_/pages/issues/tag-vocabulary';
import { CreateTicketSheet } from './create-ticket-sheet';
import { ISSUE_STATUS_LABELS } from './status-labels';

const SORT_LABELS: Record<IssueSortField, string> = {
	title: 'Title',
	status: 'Status',
	priority: 'Priority',
	size: 'Size',
	position: 'Position',
	created: 'Created',
	updated: 'Updated',
}

type IssuesSearch = {
	readonly statuses?: readonly IssueStatus[]
	readonly priority?: Priority
	readonly tags?: readonly string[]
	readonly q?: string
	readonly archived?: true
	readonly sort?: Sort<TicketSortField>
}

type IssueFiltersProps = {
	readonly project: string
	readonly defaultStatuses?: readonly IssueStatus[]
}

const IssueFilters = ({ project, defaultStatuses }: IssueFiltersProps) => {
	const search = useSearch({ strict: false }) as IssuesSearch
	const statuses = search.archived ? search.statuses : (search.statuses ?? defaultStatuses)
	const navigate = useNavigate()

	const setFilter = (patch: Partial<IssuesSearch>) => {
		void navigate({ to: '.', search: (prev: Record<string, unknown>) => ({ ...prev, ...patch }) })
	}

	const chips: ActiveFilter[] = []

	const hiding =
		defaultStatuses &&
		!search.archived &&
		defaultChip(FILTER_KEY.STATUSES, search.statuses, ISSUE_STATUSES, defaultStatuses, status => ISSUE_STATUS_LABELS[status].toLowerCase(), all => {
			setFilter({ statuses: all })
		})
	if (hiding) chips.push(hiding)

	chips.push(
		...chipPerValue(FILTER_KEY.STATUSES, search.statuses, status => ISSUE_STATUS_LABELS[status], statuses => {
			setFilter({ statuses })
		}),
	)
	if (search.archived) {
		chips.push({
			key: FILTER_KEY.ARCHIVED,
			label: 'Archived',
			onRemove: () => {
				setFilter({ archived: undefined })
			},
		})
	}
	if (search.priority !== undefined) {
		chips.push({
			key: FILTER_KEY.PRIORITY,
			label: search.priority,
			onRemove: () => {
				setFilter({ priority: undefined })
			},
		})
	}
	if (search.tags !== undefined) {
		chips.push({
			key: FILTER_KEY.TAGS,
			label: search.tags.join(', '),
			onRemove: () => {
				setFilter({ tags: undefined })
			},
		})
	}

	return (
		<FilterBar
			placeholder='Search...'
			term={search.q}
			onSearch={q => {
				setFilter({ q })
			}}
			chips={chips}
			trailing={
				<div className='flex items-center gap-2'>
					<SortMenu
						fields={TICKET_SORT_FIELDS}
						labels={SORT_LABELS}
						defaultLabel='Status, priority'
						sort={search.sort}
						onChange={sort => {
							setFilter({ sort })
						}}
					/>
					<CreateTicketSheet project={project} />
				</div>
			}
		>
			<FilterMenuItem label='Status'>
				{ISSUE_STATUSES.map(status => (
					<FilterCheckboxItem
						key={status}
						label={ISSUE_STATUS_LABELS[status]}
						checked={statuses?.includes(status) ?? false}
						onCheckedChange={() => {
							setFilter({ statuses: toggle<IssueStatus>(statuses, status) })
						}}
					/>
				))}
			</FilterMenuItem>

			<FilterMenuItem label='Priority'>
				{PRIORITIES.map(priority => (
					<FilterCheckboxItem
						key={priority}
						label={priority}
						checked={search.priority === priority}
						onCheckedChange={() => {
							setFilter({ priority: search.priority === priority ? undefined : (priority as Priority) })
						}}
					/>
				))}
			</FilterMenuItem>

			<FilterCheckboxItem
				label='Archived'
				checked={search.archived === true}
				onCheckedChange={() => {
					setFilter({ archived: search.archived ? undefined : true })
				}}
			/>

			<FilterMenuItem label='Tags'>
				<div className='max-h-75 overflow-y-auto'>
					{[...CONTEXT_TAGS, ...KIND_TAGS].map(tag => (
						<FilterCheckboxItem
							key={tag}
							label={tag}
							checked={search.tags?.includes(tag) ?? false}
							onCheckedChange={() => {
								setFilter({ tags: toggle(search.tags, tag) })
							}}
						/>
					))}
				</div>
			</FilterMenuItem>
		</FilterBar>
	)
}

export { IssueFilters };
