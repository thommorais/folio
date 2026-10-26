import { useParams } from '@tanstack/react-router';
import { DropdownMenuItem } from '@thom/ui/dropdown-menu';
import { useIssues } from '@thom/folio-ui/app/use-issues';
import { ActiveFilter, FilterBar, FilterCheckboxItem, FilterMenuItem, toggle, FILTER_KEY } from '@thom/folio-ui/components/list/filter-bar';
import { SortMenu } from '@thom/folio-ui/components/list/sort-menu';
import { ADDRESSABLE_KINDS, type AddressableKind } from '@thom/folio-domain/core/domain/entry';
import { ENTRY_SORT_FIELDS, type EntrySortField } from '@thom/folio-domain/core/ports/sort';
import { Status } from '@thom/folio-domain/lib/async-status';
import { CONTEXT_TAGS, KIND_TAGS } from '@thom/folio-ui/pages/issues/tag-vocabulary';
import { journalFilters, useListFilters } from '@thom/folio-ui/routing/list-filters';
import { ENTRY_KIND_LABELS } from './kind-labels';
import { ISSUE_KIND } from '@thom/folio-domain/core/domain/issue';
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const SORT_LABELS: Record<EntrySortField, string> = {
	title: 'Title',
	slug: 'Slug',
	created: 'Created',
	updated: 'Updated',
}

const JournalFilters = () => {
	const { slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/journal/' })
	const [search, setFilter] = useListFilters(journalFilters)
	const tickets = useIssues(useProjectRef(slug), { kind: ISSUE_KIND.TICKET })

	const ticketTitle = (id: string): string =>
		tickets.status === Status.Ready ? (tickets.issues.find(entry => entry.id === id)?.title ?? id) : id

	const chips: ActiveFilter[] = []

	if (search.kinds !== undefined) {
		chips.push({
			key: FILTER_KEY.KINDS,
			label: search.kinds.map(kind => ENTRY_KIND_LABELS[kind]).join(', '),
			onRemove: () => {
				setFilter({ kinds: undefined })
			},
		})
	}
	if (search.ticket !== undefined) {
		chips.push({
			key: FILTER_KEY.TICKET,
			label: ticketTitle(search.ticket),
			onRemove: () => {
				setFilter({ ticket: undefined })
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
			placeholder='Search the journal...'
			term={search.q}
			onSearch={q => {
				setFilter({ q })
			}}
			chips={chips}
			trailing={
				<SortMenu
					fields={ENTRY_SORT_FIELDS}
					labels={SORT_LABELS}
					defaultLabel='Newest'
					sort={search.sort}
					onChange={sort => {
						setFilter({ sort })
					}}
				/>
			}
		>
			<FilterMenuItem label='Type'>
				{ADDRESSABLE_KINDS.map(kind => (
					<FilterCheckboxItem
						key={kind}
						label={ENTRY_KIND_LABELS[kind]}
						checked={search.kinds?.includes(kind) ?? false}
						onCheckedChange={() => {
							setFilter({ kinds: toggle<AddressableKind>(search.kinds, kind) })
						}}
					/>
				))}
			</FilterMenuItem>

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
									setFilter({ ticket: search.ticket === ticket.id ? undefined : ticket.id })
								}}
							/>
						))}
				</div>
			</FilterMenuItem>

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

export { JournalFilters };
