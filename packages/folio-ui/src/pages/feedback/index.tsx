import { Link, useParams } from '@tanstack/react-router'
import { useState } from 'react'
import { useContainer } from '@thom/folio-ui/app/container'
import { useDomain } from '@thom/folio-ui/app/use-domain'
import { useFeedback } from '@thom/folio-ui/app/use-feedback'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { StaggerItem } from '@thom/folio-ui/components/motion/stagger'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Button } from '@thom/folio-ui/components/ui/button'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import {
	FEEDBACK_KIND,
	FEEDBACK_STATUS,
	type FeedbackItem,
	feedbackUrl,
	groupFeedbackByPage,
} from '@thom/folio-domain/core/domain/feedback'
import { ISSUE_KIND } from '@thom/folio-domain/core/domain/issue'
import { Status } from '@thom/folio-domain/lib/async-status'

const dayMonth = new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short' })

const KIND_LABELS = { [FEEDBACK_KIND.THREAD]: 'Comment', [FEEDBACK_KIND.DOC]: 'Doc' } as const

const STATUS_LABELS = {
	[FEEDBACK_STATUS.OPEN]: undefined,
	[FEEDBACK_STATUS.RESOLVED]: 'Resolved',
	[FEEDBACK_STATUS.DISMISSED]: 'Dismissed',
} as const

type RowProps = {
	readonly item: FeedbackItem
	readonly nameOf: (id: string | undefined) => string
	readonly ticketSlug: string | undefined
	readonly project: string
}

const Row = ({ item, nameOf, ticketSlug, project }: RowProps) => {
	const { feedback } = useContainer()
	const { client, domain } = useScope()
	const [busy, setBusy] = useState(false)
	const [error, setError] = useState<string>()

	const run = async (action: () => Promise<{ readonly success: boolean; readonly error?: Error }>) => {
		setBusy(true)
		setError(undefined)
		const result = await action()
		setBusy(false)
		if (!result.success) setError(result.error?.message)
	}

	const replies = item.kind === FEEDBACK_KIND.THREAD ? item.messages.length - 1 : item.corrections.length
	const status = STATUS_LABELS[item.status]

	return (
		<div className='space-y-2 px-4 py-4'>
			<div className='flex items-start justify-between gap-4'>
				<p className='line-clamp-3 text-sm whitespace-pre-line'>{item.summary}</p>
				<div className='flex shrink-0 items-center gap-2'>
					{status && <Badge color='muted'>{status}</Badge>}
					<Badge color='neutral'>{KIND_LABELS[item.kind]}</Badge>
				</div>
			</div>

			<div className='flex flex-wrap items-center justify-between gap-3'>
				<p className='text-dimmer text-xs'>
					{nameOf(item.author)} · {dayMonth.format(item.createdAt)}
					{replies > 0 && ` · ${replies} ${item.kind === FEEDBACK_KIND.THREAD ? (replies === 1 ? 'reply' : 'replies') : replies === 1 ? 'correction' : 'corrections'}`}
				</p>

				<div className='flex items-center gap-2'>
					{item.issueId !== undefined && ticketSlug !== undefined && (
						<Link
							to='/$client/$domain/$slug/tickets/$ticket'
							params={{ client, domain, slug: project, ticket: ticketSlug }}
							className='text-xs underline'
						>
							Open ticket
						</Link>
					)}
					{item.issueId === undefined && (
						<Button size='sm' tone='outline' disabled={busy} onClick={() => void run(() => feedback.createTicket(item.kind, item.id))}>
							Create ticket
						</Button>
					)}
					{item.status !== FEEDBACK_STATUS.DISMISSED && (
						<Button size='sm' tone='ghost' disabled={busy} onClick={() => void run(() => feedback.dismiss(item.kind, item.id))}>
							Dismiss
						</Button>
					)}
				</div>
			</div>

			{error && <p className='text-destructive text-xs'>{error}</p>}
		</div>
	)
}

const Feedback = () => {
	const { slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/feedback/' })
	const { client, domain } = useScope()
	const ref = useProjectRef(slug)
	const [dismissed, setDismissed] = useState(false)

	const state = useFeedback(ref, dismissed)
	const roster = useDomain(client, domain)
	const tickets = useIssues(ref, { kind: ISSUE_KIND.TICKET })

	const members = roster.status === Status.Ready ? roster.domain.members : []
	const nameOf = (id: string | undefined) => {
		const member = members.find(entry => entry.userId === id)
		return member?.name || member?.email || 'Unknown reviewer'
	}
	const slugOf = (id: string | undefined) =>
		tickets.status === Status.Ready ? tickets.issues.find(issue => issue.id === id)?.slug : undefined

	const groups = state.status === Status.Ready ? groupFeedbackByPage(state.items) : []

	return (
		<div className='space-y-4'>
			<label className='text-dim flex items-center gap-2 text-sm'>
				<input type='checkbox' checked={dismissed} onChange={event => setDismissed(event.target.checked)} />
				Show dismissed
			</label>

			{state.status === Status.Failed && <LoadError message={state.message} />}

			{state.status === Status.Ready && state.items.length === 0 && (
				<EmptyState
					message='No feedback yet.'
					command={`folio project site add <host> -p ${ref}`}
				/>
			)}

			{groups.map(group => (
				<section key={`${group.host}${group.page}`} className='space-y-2'>
					<a
						href={feedbackUrl(group.host, group.page)}
						target='_blank'
						rel='noreferrer'
						className='text-dim hover:text-foreground block font-mono text-xs transition-colors'
					>
						{group.host}
						{group.page}
					</a>
					<ul className='border-border divide-border divide-y border'>
						{group.items.map((item, index) => (
							<StaggerItem key={`${item.kind}:${item.id}`} index={index} as='li'>
								<Row item={item} nameOf={nameOf} ticketSlug={slugOf(item.issueId)} project={slug} />
							</StaggerItem>
						))}
					</ul>
				</section>
			))}
		</div>
	)
}

export { Feedback }
