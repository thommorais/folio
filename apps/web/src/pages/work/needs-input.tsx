import { Link } from '@tanstack/react-router'
import { Badge } from '@thom/ui/badge'
import { useMemo } from 'react'
import { useIssues } from '_/app/use-issues'
import { IssueLine } from '_/components/issue/issue-line'
import { LoadError } from '_/components/load-error'
import { needsInput } from '_/core/domain/needs-input'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'

type Scope = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

const NeedsInput = ({ scope }: { readonly scope: Scope }) => {
	const issues = useIssues(useProjectRef(scope.slug))
	const waiting = useMemo(() => (issues.status === Status.Ready ? needsInput(issues.issues) : []), [issues])

	if (issues.status === Status.Failed) return <LoadError message={issues.message} />
	if (waiting.length === 0) return null

	return (
		<section className='space-y-2'>
			<header className='flex items-baseline gap-2'>
				<span className='text-dim text-xs tracking-widest uppercase'>Needs your input</span>
				<span className='text-dimmer text-xs tabular-nums'>{waiting.length}</span>
			</header>
			<ul className='border-border divide-border divide-y border'>
				{waiting.map(issue => (
					<li key={issue.id}>
						<Link
							to='/$client/$domain/$slug/tickets/$ticket'
							params={{ ...scope, ticket: issue.slug }}
							className='hover:bg-accent block px-4 py-3 transition-colors'
						>
							{/* Status and tags already show pending and decision; the wayfinder type has no other mark here. */}
							<IssueLine issue={issue} extra={issue.wayfinder !== undefined && <Badge>{issue.wayfinder}</Badge>} />
						</Link>
					</li>
				))}
			</ul>
		</section>
	)
}

export { NeedsInput }
