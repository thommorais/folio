import { Link, useParams } from '@tanstack/react-router'
import { cn } from '@thom/libs/cn'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Tag } from '@thom/folio-ui/components/issue/tag'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import { WorkLog } from '@thom/folio-ui/components/record/work-log'
import { ShareSheet } from '@thom/folio-ui/components/share/share-sheet'
import { usePlan } from '@thom/folio-ui/app/use-plan'
import { IssueRef } from '@thom/folio-ui/components/issue/issue-ref'
import { PLAN_STATUS, type Plan, type PlanStatus } from '@thom/folio-domain/core/domain/plan'
import { PLAN_STATUS_LABELS } from '@thom/folio-ui/pages/plans/status-labels'
import { Status } from '@thom/folio-domain/lib/async-status'
import { SHARE_KIND } from '@thom/folio-domain/core/domain/share'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { Flash } from '@thom/folio-ui/components/motion/flash'
import { IssueLine } from '@thom/folio-ui/components/issue/issue-line'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { progressLabel, stepProgress } from '@thom/folio-domain/core/domain/step-progress'
import { ParentLine } from '@thom/folio-ui/components/record/parent-line'
import { parentOfPlan } from '@thom/folio-domain/core/domain/parent-target'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'
import type { Issue } from '@thom/folio-domain/core/domain/issue'
import { memo } from 'react'

const formatDate = (date: Date): string =>
	date.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })

const statusColor = (status: PlanStatus) => {
	if (status === PLAN_STATUS.ABANDONED) return 'destructive' as const

	return status === PLAN_STATUS.DONE ? ('active' as const) : ('neutral' as const)
}

const PlanHeader = memo(function PlanHeader({
	plan,
	project,
	progress,
}: {
	readonly plan: Plan
	readonly project: string
	readonly progress: string | undefined
}) {
	return (
		<header className='space-y-3'>
			<ParentLine project={project} target={parentOfPlan(plan)} />
			<div className='flex items-start justify-between gap-4'>
				<Heading className={cn(plan.status === PLAN_STATUS.DONE && 'text-dim line-through')}>{plan.title}</Heading>
				<ShareSheet target={{ kind: SHARE_KIND.PLAN, id: plan.id, projectId: plan.projectId }} />
			</div>

			<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
				<Badge color={statusColor(plan.status)}>{PLAN_STATUS_LABELS[plan.status]}</Badge>
				<span>Updated {formatDate(plan.updatedAt)}</span>
				{progress !== undefined && <span>{progress}</span>}
				{plan.ticketId && <IssueRef project={project} id={plan.ticketId} />}
				{plan.tags.map(tag => (
					<Tag key={tag} tag={tag} />
				))}
			</div>
		</header>
	)
})

const PlanSteps = memo(function PlanSteps({
	project,
	steps,
}: {
	readonly project: string
	readonly steps: readonly Issue[]
}) {
	const { client, domain } = useScope()

	if (steps.length === 0) return null

	return (
		<section className='space-y-2'>
			<h2 className='text-base font-medium'>Tickets</h2>
			<ul className='border-border divide-border divide-y border'>
				{steps.map(step => (
					<li key={step.id}>
						<Link
							to='/$client/$domain/$slug/tickets/$ticket'
							params={{ client, domain, slug: project, ticket: step.slug }}
							data-row
							className='hover:bg-accent/40 active:bg-accent/60 relative block px-4 py-2.5 transition-colors'
						>
							<Flash on={step.updatedAt.getTime()} />
							<IssueLine issue={step} />
						</Link>
					</li>
				))}
			</ul>
		</section>
	)
})

const NO_STEPS: readonly Issue[] = []

const PlanBody = ({ plan, project }: { readonly plan: Plan; readonly project: string }) => {
	const state = useIssues(useProjectRef(project), { planId: plan.id })
	const steps = state.status === Status.Ready ? state.issues : NO_STEPS
	const progress = state.status === Status.Ready ? progressLabel(stepProgress(steps)) : undefined

	return (
		<article className='space-y-8'>
			<PlanHeader plan={plan} project={project} progress={progress} />

			{plan.goal ? <Markdown>{plan.goal}</Markdown> : <p className='text-dim text-sm'>This plan has no goal yet.</p>}

			<PlanSteps project={project} steps={steps} />

			<WorkLog project={project} planId={plan.id} />
		</article>
	)
}

const PlanDetail = () => {
	const { client, domain, slug, plan } = useParams({ from: '/_authenticated/$client/$domain/$slug/plans/$plan' })
	const state = usePlan(useProjectRef(slug), plan)

	if (state.status === Status.Idle || state.status === Status.Loading) {
		return null
	}

	if (state.status === Status.Gone) {
		return (
			<RecordGone title={state.title}>
				<Link to='/$client/$domain/$slug/plans' params={{ client, domain, slug }} className='text-sm underline'>
					Back to plans
				</Link>
			</RecordGone>
		)
	}

	if (state.status === Status.Failed) {
		return <LoadError message={state.message} />
	}

	return <PlanBody key={state.plan.id} plan={state.plan} project={slug} />
}

export { PlanBody, PlanDetail }
