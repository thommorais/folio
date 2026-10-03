import { Link } from '@tanstack/react-router'
import { ArrowUp } from 'lucide-react'
import { useIssueById } from '_/app/use-issue'
import { usePlan } from '_/app/use-plan'
import { ISSUE_KIND } from '_/core/domain/issue'
import type { ParentTarget } from '_/core/domain/parent-target'
import { Status } from '_/lib/async-status'
import { useScope } from '_/routing/use-scope'

const LIST_LABELS = { tickets: 'Tickets', todos: 'Todos', plans: 'Plans' } as const

const className = 'text-dim hover:text-foreground flex min-w-0 items-center gap-1.5 text-xs transition-colors'

const Row = ({ children }: { readonly children: React.ReactNode }) => <div className='flex min-h-5 min-w-0'>{children}</div>

const ToIssue = ({ project, id }: { readonly project: string; readonly id: string }) => {
	const { client, domain } = useScope()
	const state = useIssueById(project, id)

	if (state.status !== Status.Ready) return <Row>{null}</Row>

	const { issue } = state

	return (
		<Row>
			<Link
				to={issue.kind === ISSUE_KIND.TODO ? '/$client/$domain/$slug/todos/$todo' : '/$client/$domain/$slug/tickets/$ticket'}
				params={{ client, domain, slug: project, ticket: issue.slug, todo: issue.slug }}
				className={className}
			>
				<ArrowUp className='size-3 shrink-0' aria-hidden />
				<span className='truncate'>{issue.title}</span>
			</Link>
		</Row>
	)
}

const ToPlan = ({ project, id }: { readonly project: string; readonly id: string }) => {
	const { client, domain } = useScope()
	const state = usePlan(project, id)

	if (state.status !== Status.Ready) return <Row>{null}</Row>

	return (
		<Row>
			<Link
				to='/$client/$domain/$slug/plans/$plan'
				params={{ client, domain, slug: project, plan: state.plan.id }}
				className={className}
			>
				<ArrowUp className='size-3 shrink-0' aria-hidden />
				<span className='truncate'>{state.plan.title}</span>
			</Link>
		</Row>
	)
}

export const ParentLine = ({ project, target }: { readonly project: string; readonly target: ParentTarget }) => {
	const { client, domain } = useScope()

	if (target.type === 'issue') return <ToIssue project={project} id={target.id} />
	if (target.type === 'plan') return <ToPlan project={project} id={target.id} />

	return (
		<Row>
			<Link
				to={`/$client/$domain/$slug/${target.list}`}
				params={{ client, domain, slug: project }}
				className={className}
			>
				<ArrowUp className='size-3 shrink-0' aria-hidden />
				{LIST_LABELS[target.list]}
			</Link>
		</Row>
	)
}
