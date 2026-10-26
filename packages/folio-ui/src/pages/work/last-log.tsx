import { Link } from '@tanstack/react-router'
import { useEntries } from '@thom/folio-ui/app/use-entries'
import { useIssueById } from '@thom/folio-ui/app/use-issue'
import { usePlan } from '@thom/folio-ui/app/use-plan'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { MarkdownPreview } from '@thom/folio-ui/components/markdown/preview'
import { ENTRY_KIND } from '@thom/folio-domain/core/domain/entry'
import { logTarget, type LogTarget } from '@thom/folio-domain/core/domain/log-target'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

type Scope = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

const TargetLink = ({ scope, target }: { readonly scope: Scope; readonly target: LogTarget }) => {
	const className = 'hover:text-foreground transition-colors'

	if (target.kind === 'plan') {
		return (
			<Link to='/$client/$domain/$slug/plans/$plan' params={{ ...scope, plan: target.ref }} className={className}>
				{target.title}
			</Link>
		)
	}

	return (
		<Link to='/$client/$domain/$slug/tickets/$ticket' params={{ ...scope, ticket: target.ref }} className={className}>
			{target.title}
		</Link>
	)
}

const LastLog = ({ scope }: { readonly scope: Scope }) => {
	const logs = useEntries(useProjectRef(scope.slug), { kind: ENTRY_KIND.LOG, limit: 1 })
	const entry = logs.status === Status.Ready ? logs.entries.at(0) : undefined
	const issue = useIssueById(useProjectRef(scope.slug), entry?.issueId ?? '')
	const plan = usePlan(useProjectRef(scope.slug), entry?.planId)

	if (logs.status === Status.Failed) return <LoadError message={logs.message} />
	if (entry === undefined) return null

	const target = logTarget(
		entry,
		issue.status === Status.Ready ? [issue.issue] : [],
		plan.status === Status.Ready ? [plan.plan] : [],
	)

	return (
		<section className='space-y-2'>
			<header className='text-dim text-xs tracking-widest uppercase'>Last log</header>
			<div className='border-border space-y-1 border px-4 py-3'>
				<MarkdownPreview className='line-clamp-3 text-sm'>{entry.body}</MarkdownPreview>
				<p className='text-dimmer flex gap-2 text-xs'>
					<span>{entry.createdAt.toLocaleString()}</span>
					{target !== undefined && (
						<>
							<span aria-hidden>·</span>
							<TargetLink scope={scope} target={target} />
						</>
					)}
				</p>
			</div>
		</section>
	)
}

export { LastLog }
