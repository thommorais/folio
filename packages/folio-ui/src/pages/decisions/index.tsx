import { useNavigate, useParams } from '@tanstack/react-router'
import { useState } from 'react'
import { useDecisions } from '@thom/folio-ui/app/use-decisions'
import { useDomain } from '@thom/folio-ui/app/use-domain'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import {
	FILTER_KEY,
	FilterBar,
	FilterCheckboxItem,
	FilterMenuItem,
	chipPerValue,
	toggle,
} from '@thom/folio-ui/components/list/filter-bar'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { AnimatedNumber } from '@thom/folio-ui/components/motion/animated-number'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { cn } from '@thom/libs/cn'
import {
	DECISION_STATUS,
	DECISION_STATUSES,
	type Decision,
	type DecisionStatus,
	decisionSummary,
	isInForce,
} from '@thom/folio-domain/core/domain/decision'
import { ISSUE_KIND } from '@thom/folio-domain/core/domain/issue'
import { Status } from '@thom/folio-domain/lib/async-status'
import { DecisionSheet } from './decision-sheet'
import { DECISION_LABELS, DecisionStatusBadge, shortDate } from './status'

type CardProps = {
	readonly label: string
	readonly value: number
	readonly detail: string
	readonly statuses: readonly DecisionStatus[]
	readonly shown: readonly DecisionStatus[] | undefined
	readonly onShow: (statuses: readonly DecisionStatus[] | undefined) => void
}

const sameStatuses = (a: readonly DecisionStatus[] | undefined, b: readonly DecisionStatus[]) =>
	a !== undefined && a.length === b.length && b.every(status => a.includes(status))

const SummaryCard = ({ label, value, detail, statuses, shown, onShow }: CardProps) => {
	const active = sameStatuses(shown, statuses)
	return (
		<button
			type='button'
			aria-pressed={active}
			onClick={() => onShow(active ? undefined : statuses)}
			className={cn(
				'border-border hover:border-dim flex flex-col items-start border p-5 text-left transition-colors',
				active && 'border-foreground',
			)}
		>
			<span className='font-serif text-3xl tabular-nums'>
				<AnimatedNumber value={value} />
			</span>
			<span className='mt-3 text-sm'>{label}</span>
			<span className='text-dimmer text-xs'>{detail}</span>
		</button>
	)
}

const column = 'border-border border-r px-4 last:border-r-0'

type RowProps = {
	readonly decision: Decision
	readonly ticket: string | undefined
	readonly onOpen: () => void
}

const DecisionRow = ({ decision, ticket, onOpen }: RowProps) => {
	const retired = !isInForce(decision.status)
	return (
		<tr
			tabIndex={0}
			data-row
			onClick={onOpen}
			onKeyDown={event => {
				if (event.key === 'Enter') onOpen()
			}}
			className='border-border hover:bg-accent/40 focus-visible:bg-accent/40 h-11 cursor-pointer border-t text-sm outline-none'
		>
			<td className={cn(column, 'text-dim font-mono text-xs whitespace-nowrap', retired && 'line-through')}>
				{decision.ref}
			</td>
			<td className={cn(column, 'max-w-0 w-full')}>
				<span className={cn('block truncate', retired && 'text-dim line-through')}>{decision.content.title}</span>
			</td>
			<td className={column}>
				<DecisionStatusBadge status={decision.status} />
			</td>
			<td className={cn(column, 'text-dim hidden truncate text-xs md:table-cell')}>{ticket ?? '–'}</td>
			<td className={cn(column, 'text-dim text-xs whitespace-nowrap tabular-nums')}>
				{shortDate.format(decision.decidedAt ?? decision.createdAt)}
			</td>
			<td className={cn(column, 'text-dim hidden text-xs tabular-nums sm:table-cell')}>v{decision.version}</td>
		</tr>
	)
}

const Decisions = () => {
	const params = useParams({ strict: false }) as { readonly slug: string; readonly number?: string }
	const navigate = useNavigate()
	const { client, domain } = useScope()
	const slug = params.slug
	const ref = useProjectRef(slug)
	const state = useDecisions(ref)
	const roster = useDomain(client, domain)
	const tickets = useIssues(ref, { kind: ISSUE_KIND.TICKET })
	const [term, setTerm] = useState<string>()
	const [shown, setShown] = useState<readonly DecisionStatus[]>()

	const members = roster.status === Status.Ready ? roster.domain.members : []
	const nameOf = (id: string | undefined) => {
		const member = members.find(entry => entry.userId === id)
		return member?.name || member?.email || 'Unknown'
	}
	const ticketSlugOf = (id: string | undefined) =>
		id && tickets.status === Status.Ready ? tickets.issues.find(issue => issue.id === id)?.slug : undefined

	const open = (number: number) =>
		void navigate({
			to: '/$client/$domain/$slug/decisions/$number',
			params: { client, domain, slug, number: String(number) },
		})
	const close = () => void navigate({ to: '/$client/$domain/$slug/decisions', params: { client, domain, slug } })
	const opened = params.number === undefined ? undefined : Number(params.number)

	if (state.status === Status.Loading) return null
	if (state.status === Status.Failed) return <LoadError message={state.message} />

	if (state.decisions.length === 0) {
		return (
			<EmptyState
				message='No decisions yet. Finishing a grilling interview proposes one for each question marked durable.'
				command={`folio adr list -p ${ref}`}
			/>
		)
	}

	const summary = decisionSummary(state.decisions)
	const query = term?.trim().toLowerCase()
	const visible = state.decisions.filter(
		decision =>
			(shown === undefined || shown.includes(decision.status)) &&
			(!query || decision.content.title.toLowerCase().includes(query) || decision.ref.toLowerCase().includes(query)),
	)
	const cards = { shown, onShow: setShown }

	return (
		<div className='space-y-6'>
			<div className='grid grid-cols-2 gap-3 lg:grid-cols-4'>
				<SummaryCard
					label='Proposed'
					value={summary.proposed}
					detail='Waiting for a decision'
					statuses={[DECISION_STATUS.PROPOSED]}
					{...cards}
				/>
				<SummaryCard
					label='Accepted'
					value={summary.accepted}
					detail='In force'
					statuses={[DECISION_STATUS.ACCEPTED]}
					{...cards}
				/>
				<SummaryCard
					label='Retired'
					value={summary.retired}
					detail='Superseded or deprecated'
					statuses={[DECISION_STATUS.SUPERSEDED, DECISION_STATUS.DEPRECATED]}
					{...cards}
				/>
				<SummaryCard
					label='Rejected'
					value={summary.rejected}
					detail='Not taken'
					statuses={[DECISION_STATUS.REJECTED]}
					{...cards}
				/>
			</div>

			<FilterBar
				placeholder='Search decisions...'
				term={term}
				onSearch={setTerm}
				chips={chipPerValue(FILTER_KEY.STATUSES, shown, status => DECISION_LABELS[status], setShown)}
			>
				<FilterMenuItem label='Status'>
					{DECISION_STATUSES.map(status => (
						<FilterCheckboxItem
							key={status}
							label={DECISION_LABELS[status]}
							checked={shown?.includes(status) ?? false}
							onCheckedChange={() => setShown(toggle(shown, status))}
						/>
					))}
				</FilterMenuItem>
			</FilterBar>

			<div className='border-border overflow-x-auto border'>
				<table className='w-full border-collapse'>
					<thead>
						<tr className='text-dim h-10 text-left text-xs'>
							<th className={cn(column, 'font-normal')}>ADR</th>
							<th className={cn(column, 'font-normal')}>Title</th>
							<th className={cn(column, 'font-normal')}>Status</th>
							<th className={cn(column, 'hidden font-normal md:table-cell')}>Ticket</th>
							<th className={cn(column, 'font-normal')}>Date</th>
							<th className={cn(column, 'hidden font-normal sm:table-cell')}>Version</th>
						</tr>
					</thead>
					<tbody>
						{visible.map(decision => (
							<DecisionRow
								key={decision.id}
								decision={decision}
								ticket={ticketSlugOf(decision.issueId)}
								onOpen={() => open(decision.number)}
							/>
						))}
					</tbody>
				</table>
				{visible.length === 0 && (
					<p className='text-dim border-border border-t px-4 py-6 text-sm'>No decisions match.</p>
				)}
			</div>

			<DecisionSheet
				project={ref}
				slug={slug}
				number={opened}
				nameOf={nameOf}
				ticketSlugOf={ticketSlugOf}
				onClose={close}
			/>
		</div>
	)
}

export { Decisions }
