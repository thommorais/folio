import { Link } from '@tanstack/react-router'
import { entities, type Entity } from '@thom/folio-ui/app/counts'

const labels: Record<Entity, string> = {
	tickets: 'Tickets',
	plans: 'Plans',
	journal: 'Journal',
	logs: 'Logs',
}

const routes: Record<Entity, string> = {
	tickets: '/$client/$domain/$slug/tickets',
	plans: '/$client/$domain/$slug/plans',
	journal: '/$client/$domain/$slug/journal',
	logs: '/$client/$domain/$slug/logs',
}

type Props = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

// Tabs rather than cards, so the nav no longer reads as one more row of the
// work page's stat cards.
const tab = 'text-dim hover:text-foreground -mb-px border-b border-transparent pb-2 text-sm transition-colors'
const activeTab = { className: 'text-foreground border-foreground', 'aria-current': 'page' } as const

const ProjectNav = ({ client, domain, slug }: Props) => (
	<nav aria-label='Project' className='border-border flex gap-6 border-b'>
		{entities.map(entity => (
			<Link key={entity} to={routes[entity]} params={{ client, domain, slug }} className={tab} activeProps={activeTab}>
				{labels[entity]}
			</Link>
		))}
		<Link
			to='/$client/$domain/$slug/decisions'
			params={{ client, domain, slug }}
			className={tab}
			activeProps={activeTab}
		>
			Decisions
		</Link>
		<Link
			to='/$client/$domain/$slug/feedback'
			params={{ client, domain, slug }}
			className={tab}
			activeProps={activeTab}
		>
			Feedback
		</Link>
	</nav>
)

export { ProjectNav }
