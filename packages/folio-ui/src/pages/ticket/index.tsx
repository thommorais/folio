import { Link, useNavigate, useParams } from '@tanstack/react-router'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Button } from '@thom/folio-ui/components/ui/button'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { clearTicketArt, showTicketArt } from '@thom/folio-ui/app/ticket-art'
import { useIssue } from '@thom/folio-ui/app/use-issue'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { usePlans } from '@thom/folio-ui/app/use-plans'
import { CopyId } from '@thom/folio-ui/components/issue/copy-id'
import { ExternalRef } from '@thom/folio-ui/components/issue/external-ref'
import { TicketNote } from '@thom/folio-ui/components/issue/ticket-note'
import { IssueLine } from '@thom/folio-ui/components/issue/issue-line'
import { IssueMenu } from '@thom/folio-ui/components/issue/issue-menu'
import { PriorityIcon } from '@thom/folio-ui/components/issue/priority-icon'
import { ResolveSheet } from '@thom/folio-ui/components/issue/resolve-sheet'
import { StatusMenu } from '@thom/folio-ui/components/issue/status-menu'
import { Tag } from '@thom/folio-ui/components/issue/tag'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { Flash } from '@thom/folio-ui/components/motion/flash'
import { ParentLine } from '@thom/folio-ui/components/record/parent-line'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import { WorkLog } from '@thom/folio-ui/components/record/work-log'
import { openBlockers } from '@thom/folio-domain/core/domain/blocked'
import { complexityOf } from '@thom/folio-domain/core/domain/complexity'
import { isTerminal, type Issue } from '@thom/folio-domain/core/domain/issue'
import { parentOfIssue } from '@thom/folio-domain/core/domain/parent-target'
import { SHARE_KIND } from '@thom/folio-domain/core/domain/share'
import { needsAnswer } from '@thom/folio-domain/core/domain/status-choices'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { useSlugSync } from '@thom/folio-ui/routing/use-slug-sync'
import { memo, useEffect, useState } from 'react'
import { Answer } from './answer'
import { MapFrontier } from './map-frontier'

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
	const state = useIssue(useProjectRef(slug), ticketSlug)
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

	return <TicketBody key={state.issue.id} project={slug} ticket={state.issue} />
}

type BodyProps = {
	readonly project: string
	readonly ticket: Issue
}

type SectionProps = {
	readonly project: string
	readonly ticketId: Issue['id']
}

const PlansSection = memo(function PlansSection({ project, ticketId }: SectionProps) {
	const plans = usePlans(useProjectRef(project), { ticketId })

	if (plans.status !== Status.Ready || plans.plans.length === 0) return null

	return (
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
	)
})

const ChildTickets = memo(function ChildTickets({
	project,
	issues,
}: {
	readonly project: string
	readonly issues: readonly Issue[]
}) {
	const { client, domain } = useScope()

	if (issues.length === 0) return null

	return (
		<Section title='Tickets'>
			<ul className='border-border divide-border divide-y border'>
				{issues.map(child => (
					<li key={child.id}>
						<Link
							to='/$client/$domain/$slug/tickets/$ticket'
							params={{ client, domain, slug: project, ticket: child.slug }}
							data-row
							className='hover:bg-accent/40 active:bg-accent/60 relative block px-4 py-2.5 transition-colors'
						>
							<Flash on={child.updatedAt.getTime()} />
							<IssueLine issue={child} extra={child.wayfinder && <Badge color='muted'>{child.wayfinder}</Badge>} />
						</Link>
					</li>
				))}
			</ul>
		</Section>
	)
})

const Tools = ({ project, ticket }: BodyProps) => {
	const { client, domain } = useScope()
	const navigate = useNavigate()
	const leave = () => void navigate({ to: '/$client/$domain/$slug/tickets', params: { client, domain, slug: project } })

	return (
		<div className='flex shrink-0 items-center gap-2'>
			<CopyId id={ticket.id} />
			<IssueMenu
				issue={ticket}
				share={{ kind: SHARE_KIND.ISSUE, id: ticket.id, projectId: ticket.projectId }}
				onDeleted={leave}
				onArchived={leave}
			/>
		</div>
	)
}

const TicketHeader = memo(function TicketHeader({
	project,
	ticket,
	openDecisions,
}: BodyProps & { readonly openDecisions: number }) {
	const siblings = useIssues(useProjectRef(project))
	const [resolving, setResolving] = useState(false)
	const canResolve = needsAnswer(ticket) && !isTerminal(ticket.status)
	const waiting = siblings.status === Status.Ready ? openBlockers(ticket, siblings.issues) : 0

	return (
		<header className='space-y-3'>
			<ParentLine project={project} target={parentOfIssue(ticket)} />
			<div className='flex items-start justify-between gap-4'>
				<Heading>{ticket.title}</Heading>
				<Tools ticket={ticket} project={project} />
			</div>

			<div className='flex flex-wrap items-center gap-2'>
				<StatusMenu issue={ticket} openDecisions={openDecisions} />
				{canResolve && (
					<>
						<Button tone='outline' size='sm' onClick={() => setResolving(true)}>
							Record the answer
						</Button>
						<ResolveSheet issue={ticket} open={resolving} onOpenChange={setResolving} />
					</>
				)}
				<span className='text-dim flex items-center gap-1.5 text-xs capitalize'>
					<PriorityIcon priority={ticket.priority} />
					{ticket.priority}
				</span>
				{ticket.archived && <Badge color='neutral'>Archived</Badge>}
				{ticket.wayfinder && <Badge color='neutral'>{ticket.wayfinder}</Badge>}
				{ticket.externalRef && <ExternalRef value={ticket.externalRef} />}
				{ticket.tags.map(tag => (
					<Tag key={tag} tag={tag} />
				))}
			</div>

			{ticket.note && <TicketNote note={ticket.note} at={ticket.noteAt} className='text-sm' />}

			{ticket.body && <Markdown>{ticket.body}</Markdown>}

			{ticket.resolution && <Answer project={project} ticket={ticket} />}

			{waiting > 0 && (
				<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
					<span>waits on {waiting}</span>
				</div>
			)}
		</header>
	)
})

const NO_CHILDREN: readonly Issue[] = []

const TicketBody = ({ project, ticket }: BodyProps) => {
	const childTickets = useIssues(useProjectRef(project), { parentId: ticket.id })
	const children = childTickets.status === Status.Ready ? childTickets.issues : NO_CHILDREN
	const childrenReady = childTickets.status === Status.Ready
	const openDecisions = children.filter(child => !isTerminal(child.status)).length
	const { complexity, childComplexity, childCount } = complexityOf(ticket, children)

	useEffect(() => {
		if (!childrenReady) return

		showTicketArt(ticket.id, { complexity, childComplexity, childCount })

		return () => clearTicketArt(ticket.id)
	}, [ticket.id, childrenReady, complexity, childComplexity, childCount])

	return (
		<div className='space-y-8'>
			<TicketHeader ticket={ticket} project={project} openDecisions={openDecisions} />
			{ticket.wayfinder === 'map' && <MapFrontier project={project} map={ticket} />}
			<ChildTickets project={project} issues={children} />
			<PlansSection project={project} ticketId={ticket.id} />
			<WorkLog project={project} issueId={ticket.id} />
		</div>
	)
}

export { TicketBody, TicketDetail }
