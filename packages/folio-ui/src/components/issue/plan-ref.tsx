import { Link } from '@tanstack/react-router'
import { usePlan } from '@thom/folio-ui/app/use-plan'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const PlanRef = ({ project, id }: { readonly project: string; readonly id: string }) => {
	const { client, domain } = useScope()
	const state = usePlan(useProjectRef(project), id)

	if (state.status !== Status.Ready) return null

	return (
		<Link
			to='/$client/$domain/$slug/plans/$plan'
			params={{ client, domain, slug: project, plan: state.plan.id }}
			className='hover:text-foreground block truncate transition-colors'
		>
			{state.plan.title}
		</Link>
	)
}

export { PlanRef }
