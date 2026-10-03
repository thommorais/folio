import { Link, useNavigate, useParams } from '@tanstack/react-router';
import { Badge } from '@thom/ui/badge';
import { Tag } from '_/components/issue/tag';
import { IssueLine } from '_/components/issue/issue-line';
import { Flash } from '_/components/motion/flash';
import { CycleChip } from '_/components/issue/cycle-chip';
import { PriorityIcon } from '_/components/issue/priority-icon';
import { Heading } from '@thom/ui/heading';
import { useCycles } from '_/app/use-cycles';
import { useIssue } from '_/app/use-issue';
import { useIssues } from '_/app/use-issues';
import { usePlans } from '_/app/use-plans';
import { Markdown } from '_/components/markdown'
import { WorkLog } from '_/components/record/work-log';
import { RecordGone } from '_/components/record/record-gone';
import { openBlockers } from '_/core/domain/blocked';
import { newestFirst } from '_/core/domain/cycle-progress';
import { ISSUE_KIND, isTerminal, type Issue } from '_/core/domain/issue';
import { Status } from '_/lib/async-status';
import { useScope } from '_/routing/use-scope';
import { useSlugSync } from '_/routing/use-slug-sync';
import { Answer } from './answer';
import { CycleTimeline } from './cycle-timeline';
import { OpenCycleButton } from './cycle-controls';
import { canOpenCycle } from '_/core/domain/cycle-actions';
import { MapFrontier } from './map-frontier';
import { SHARE_KIND } from '_/core/domain/share';
import { LoadError } from '_/components/load-error';
import { ExternalRef } from '_/components/issue/external-ref';
import { CopyId } from '_/components/issue/copy-id';
import { StatusMenu } from '_/components/issue/status-menu';
import { IssueMenu } from '_/components/issue/issue-menu';

// Each section lists the ticket's own slice of an entity. The hooks take the
// ticket id, so a ticket with no work of a given kind renders nothing rather
// than the project's whole list.
const Section = ({
	title,
	action,
	children,
}: {
	readonly title: string
	readonly action?: React.ReactNode
	readonly children: React.ReactNode
}) => (
	<section className='space-y-2'>
		<div className='flex items-center justify-between gap-4'>
			<h2 className='text-base font-medium'>{title}</h2>
			{action}
		</div>
		{children}
	</section>
)

const TicketDetail = () => {
	const {
		client,
		domain,
		slug,
		ticket: ticketSlug,
	} = useParams({ from: '/_authenticated/$client/$domain/$slug/tickets/$ticket' })
	const state = useIssue(slug, ticketSlug)

	const navigate = useNavigate()

	useSlugSync({
		current: ticketSlug,
		record: state.status === Status.Ready ? state.issue : undefined,
		rename: renamed =>
			void navigate({
				to: '/$client/$domain/$slug/tickets/$ticket',
				params: { client, domain, slug, ticket: renamed },
				replace: true,
			}),
	})

	if (state.status === Status.Idle || state.status === Status.Loading) {
		return null
	}

	if (state.status === Status.Gone) {
		return (
			<RecordGone title={state.title}>
				<Link to='/$client/$domain/$slug/tickets' params={{ client, domain, slug }} className='text-sm underline'>
					Back to tickets
				</Link>
			</RecordGone>
		)
	}

	if (state.status === Status.Failed) {
		return <LoadError message={state.message} />
	}

	return <TicketBody project={slug} ticket={state.issue} />
}

type BodyProps = {
	readonly project: string
	readonly ticket: Issue
}

const TicketBody = ({ project, ticket }: BodyProps) => {
	const { client, domain } = useScope()
	const navigate = useNavigate()
	const ticketId = ticket.id
	const leave = () => void navigate({ to: '/$client/$domain/$slug/tickets', params: { client, domain, slug: project } })
	const plans = usePlans(project, { ticketId })
	const todos = useIssues(project, { kind: ISSUE_KIND.TODO, parentId: ticketId })
	const cycles = useCycles(project, { ticketId })
	const planning = useCycles(project, { mapId: ticketId })
	const planned = planning.status === Status.Ready ? newestFirst(planning.cycles).at(0) : undefined
	const childTickets = useIssues(project, { kind: ISSUE_KIND.TICKET, parentId: ticketId })
	const maps =
		childTickets.status === Status.Ready ? childTickets.issues.filter(child => child.wayfinder === 'map') : []
	const openDecisions =
		childTickets.status === Status.Ready ? childTickets.issues.filter(child => !isTerminal(child.status)).length : 0
	const current = cycles.status === Status.Ready ? newestFirst(cycles.cycles).at(0) : undefined
	const siblings = useIssues(project)
	const parent =
		ticket.parentId !== undefined && siblings.status === Status.Ready
			? siblings.issues.find(candidate => candidate.id === ticket.parentId)
			: undefined
	const waiting = siblings.status === Status.Ready ? openBlockers(ticket, siblings.issues) : 0

	return (
		<div className='space-y-8'>
			<header className='space-y-3'>
				<div className='flex items-start justify-between gap-4'>
					<Heading>{ticket.title}</Heading>
					<div className='flex shrink-0 items-center gap-2'>
						<CopyId id={ticket.id} />
						<IssueMenu
							issue={ticket}
							share={{ kind: SHARE_KIND.ISSUE, id: ticket.id, projectId: ticket.projectId }}
							onDeleted={leave}
							onArchived={leave}
						/>
					</div>
				</div>

				<div className='flex flex-wrap items-center gap-2'>
					<StatusMenu issue={ticket} openDecisions={openDecisions} />
					<span className='text-dim flex items-center gap-1.5 text-xs capitalize'>
						<PriorityIcon priority={ticket.priority} />
						{ticket.priority}
					</span>
					{ticket.archived && <Badge color='neutral'>Archived</Badge>}
					{ticket.wayfinder && <Badge color='neutral'>{ticket.wayfinder}</Badge>}
					{current && <CycleChip cycle={current} />}
					{ticket.externalRef && <ExternalRef value={ticket.externalRef} />}
					{ticket.tags.map(tag => (
						<Tag key={tag} tag={tag} />
					))}
				</div>

				{ticket.body && <Markdown>{ticket.body}</Markdown>}

				{ticket.resolution && <Answer project={project} ticket={ticket} />}

				{(parent !== undefined || waiting > 0) && (
					<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
						{parent !== undefined && (
							<span>
								{planned !== undefined && planned.ticketId === parent.id ? `plans cycle ${planned.ordinal} of ` : 'under '}
								<Link
									to='/$client/$domain/$slug/tickets/$ticket'
									params={{ client, domain, slug: project, ticket: parent.slug }}
									className='hover:text-foreground underline underline-offset-2 transition-colors'
								>
									{parent.title}
								</Link>
							</span>
						)}
						{waiting > 0 && <span>waits on {waiting}</span>}
					</div>
				)}
			</header>

			{ticket.wayfinder === 'map' && <MapFrontier project={project} map={ticket} />}

			{cycles.status === Status.Ready && (cycles.cycles.length > 0 || canOpenCycle(ticket, cycles.cycles)) && (
				<Section
					title='Cycles'
					action={canOpenCycle(ticket, cycles.cycles) ? <OpenCycleButton ticketId={ticket.id} /> : undefined}
				>
					<CycleTimeline project={project} cycles={cycles.cycles} maps={maps} />
				</Section>
			)}

			{childTickets.status === Status.Ready && childTickets.issues.length > 0 && (
				<Section title='Tickets'>
					<ul className='border-border divide-border divide-y border'>
						{childTickets.issues.map(child => (
							<li key={child.id}>
								<Link
									to='/$client/$domain/$slug/tickets/$ticket'
									params={{ client, domain, slug: project, ticket: child.slug }}
									data-row
									className='hover:bg-accent/40 active:bg-accent/60 relative block px-4 py-2.5 transition-colors'
								>
									<Flash on={child.updatedAt.getTime()} />
									<IssueLine
										issue={child}
										extra={child.wayfinder && <Badge color='muted'>{child.wayfinder}</Badge>}
									/>
								</Link>
							</li>
						))}
					</ul>
				</Section>
			)}

			{plans.status === Status.Ready && plans.plans.length > 0 && (
				<Section title='Plans'>
					<ul className='border-border divide-border divide-y border'>
						{plans.plans.map(plan => (
							<li key={plan.id} className='flex items-center justify-between gap-4 px-4 py-3 text-sm'>
								<span>{plan.title}</span>
								<span className='text-dim shrink-0 text-xs'>{plan.status}</span>
							</li>
						))}
					</ul>
				</Section>
			)}

			{todos.status === Status.Ready && todos.issues.length > 0 && (
				<Section title='Todos'>
					<ul className='border-border divide-border divide-y border'>
						{todos.issues.map(todo => (
							<li key={todo.id}>
								<Link
									to='/$client/$domain/$slug/todos/$todo'
									params={{ client, domain, slug: project, todo: todo.slug }}
									data-row
									className='hover:bg-accent/40 active:bg-accent/60 relative block px-4 py-2.5 transition-colors'
								>
									<Flash on={todo.updatedAt.getTime()} />
									<IssueLine issue={todo} strike />
								</Link>
							</li>
						))}
					</ul>
				</Section>
			)}

			<WorkLog project={project} issueId={ticketId} />
		</div>
	)
}

export { TicketBody, TicketDetail };
