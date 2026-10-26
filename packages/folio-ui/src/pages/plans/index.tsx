import { Link, useParams } from '@tanstack/react-router'
import { cn } from '@thom/libs/cn'
import { Tag } from '@thom/folio-ui/components/issue/tag'
import { StaggerItem } from '@thom/folio-ui/components/motion/stagger'
import { Flash } from '@thom/folio-ui/components/motion/flash'
import { MarkdownPreview } from '@thom/folio-ui/components/markdown/preview'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import { usePlans } from '@thom/folio-ui/app/use-plans'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import { GroupHeader } from '@thom/folio-ui/components/group/group-header'
import { ISSUE_KIND } from '@thom/folio-domain/core/domain/issue'
import { groupPlans } from '@thom/folio-domain/core/domain/grouping'
import { DEFAULT_PLAN_STATUSES, PLAN_STATUS, type Plan } from '@thom/folio-domain/core/domain/plan'
import { PlanFilters } from './plan-filters'
import { PLAN_STATUS_LABELS } from './status-labels'
import { plansFilters, useListFilters } from '@thom/folio-ui/routing/list-filters'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { Status } from '@thom/folio-domain/lib/async-status'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const Row = ({ plan, project }: { readonly plan: Plan; readonly project: string }) => {
	const { client, domain } = useScope()

	return (
		<Link
			to='/$client/$domain/$slug/plans/$plan'
			params={{ client, domain, slug: project, plan: plan.id }}
			data-row
			className='hover:bg-accent/40 active:bg-accent/60 relative block space-y-2 px-4 py-4 transition-colors'
		>
			<Flash on={plan.updatedAt.getTime()} />
			<div className='flex items-start justify-between gap-4'>
				<h3 className={cn('text-sm font-medium', plan.status === PLAN_STATUS.DONE && 'text-dim line-through')}>{plan.title}</h3>
				<span className='text-dim shrink-0 text-xs'>{PLAN_STATUS_LABELS[plan.status]}</span>
			</div>

			{plan.goal && <MarkdownPreview>{plan.goal}</MarkdownPreview>}

			{plan.tags.length > 0 && (
				<div className='flex flex-wrap items-center gap-2 pt-1'>
					{plan.tags.map(tag => (
						<Tag key={tag} tag={tag} />
					))}
				</div>
			)}
		</Link>
	)
}

const Plans = () => {
	const { slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/plans/' })
	const [search] = useListFilters(plansFilters)

	const state = usePlans(useProjectRef(slug), {
		ticketId: search.ticket,
		status: search.statuses ?? DEFAULT_PLAN_STATUSES,
		tags: search.tags,
		search: search.q,
		sort: search.sort,
	})

	const tickets = useIssues(useProjectRef(slug), { kind: ISSUE_KIND.TICKET })
	const groups = state.status === Status.Ready ? groupPlans(state.plans, tickets.status === Status.Ready ? tickets.issues : []) : []

	const filtered =
		search.q !== undefined || search.statuses !== undefined || search.tags !== undefined || search.ticket !== undefined

	return (
		<div className='space-y-4'>
			<PlanFilters />

			{state.status === Status.Failed && <LoadError message={state.message} />}

			{state.status === Status.Ready && state.plans.length === 0 && filtered && (
				<p className='text-dim text-sm'>No plans match.</p>
			)}

			{state.status === Status.Ready && state.plans.length === 0 && !filtered && (
				<EmptyState message='No active plans.' command={`folio plan create "<title>" -p ${slug}`} />
			)}

			{state.status === Status.Ready &&
				groups.map(({ target, items }) => (
					<section key={target ? `${target.kind}:${target.id}` : 'none'} className='space-y-2'>
						{(target !== undefined || groups.length > 1) && <GroupHeader target={target} slug={slug} />}
						<ul className='border-border divide-border divide-y border'>
							{items.map((plan, index) => (
								<StaggerItem key={plan.id} index={index} as='li'>
									<Row plan={plan} project={slug} />
								</StaggerItem>
							))}
						</ul>
					</section>
				))}
		</div>
	)
}

export { Plans }
