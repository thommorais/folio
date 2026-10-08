import { Link } from '@tanstack/react-router'
import { useIssueById } from '_/app/use-issue'
import { Status } from '_/lib/async-status'
import { useScope } from '_/routing/use-scope'
import { StatusIcon } from './status-icon'
import { useProjectRef } from '_/routing/use-project-ref'

const IssueRef = ({ project, id }: { readonly project: string; readonly id: string }) => {
	const { client, domain } = useScope()
	const state = useIssueById(useProjectRef(project), id)

	if (state.status !== Status.Ready) return null

	const { issue } = state

	return (
		<Link
			to='/$client/$domain/$slug/tickets/$ticket'
			params={{ client, domain, slug: project, ticket: issue.slug }}
			className='hover:text-foreground flex min-w-0 items-center gap-1.5 transition-colors'
		>
			<StatusIcon status={issue.status} />
			<span className='truncate'>{issue.title}</span>
		</Link>
	)
}

export { IssueRef }
