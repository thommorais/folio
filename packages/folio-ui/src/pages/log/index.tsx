import { Link, useParams } from '@tanstack/react-router'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { useEntryById } from '@thom/folio-ui/app/use-entry'
import { useIssueById } from '@thom/folio-ui/app/use-issue'
import { usePlan } from '@thom/folio-ui/app/use-plan'
import { ExternalRef } from '@thom/folio-ui/components/issue/external-ref'
import { Tag } from '@thom/folio-ui/components/issue/tag'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import type { Entry } from '@thom/folio-domain/core/domain/entry'
import { logTarget } from '@thom/folio-domain/core/domain/log-target'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'
import { useScope } from '@thom/folio-ui/routing/use-scope'

const formatDate = (date: Date): string =>
	date.toLocaleString(undefined, {
		year: 'numeric',
		month: 'short',
		day: 'numeric',
		hour: 'numeric',
		minute: '2-digit',
	})

const LogBody = ({ project, entry }: { readonly project: string; readonly entry: Entry }) => {
	const { client, domain } = useScope()
	const ref = useProjectRef(project)
	const issue = useIssueById(ref, entry.issueId ?? '')
	const plan = usePlan(ref, entry.planId)

	const target = logTarget(
		entry,
		issue.status === Status.Ready ? [issue.issue] : [],
		plan.status === Status.Ready ? [plan.plan] : [],
	)
	const linkClass = 'hover:text-foreground underline underline-offset-2 transition-colors'

	return (
		<article className='space-y-8'>
			<header className='space-y-3'>
				<Heading>Log, {formatDate(entry.createdAt)}</Heading>

				<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
					{entry.branch && <span className='font-mono'>{entry.branch}</span>}
					{entry.pr && <span className='font-mono'>#{entry.pr}</span>}
					{entry.externalRef && <ExternalRef value={entry.externalRef} />}
					{entry.tags.map(tag => (
						<Tag key={tag} tag={tag} />
					))}
				</div>

				{target !== undefined && (
					<p className='text-dimmer text-xs'>
						under{' '}
						{target.kind === 'ticket' ? (
							<Link
								to='/$client/$domain/$slug/tickets/$ticket'
								params={{ client, domain, slug: project, ticket: target.ref }}
								className={linkClass}
							>
								{target.title}
							</Link>
						) : (
							<Link
								to='/$client/$domain/$slug/plans/$plan'
								params={{ client, domain, slug: project, plan: target.ref }}
								className={linkClass}
							>
								{target.title}
							</Link>
						)}
					</p>
				)}
			</header>

			{entry.body ? <Markdown>{entry.body}</Markdown> : <p className='text-dim text-sm'>This log is empty.</p>}
		</article>
	)
}

const LogDetail = () => {
	const { client, domain, slug, log } = useParams({ from: '/_authenticated/$client/$domain/$slug/logs/$log' })
	const state = useEntryById(useProjectRef(slug), log)

	if (state.status === Status.Idle || state.status === Status.Loading) return null

	if (state.status === Status.Gone) {
		return (
			<RecordGone title={state.title}>
				<Link to='/$client/$domain/$slug/logs' params={{ client, domain, slug }} className='text-sm underline'>
					Back to the logs
				</Link>
			</RecordGone>
		)
	}

	if (state.status === Status.Failed) return <LoadError message={state.message} />

	return <LogBody key={state.entry.id} project={slug} entry={state.entry} />
}

export { LogDetail }
