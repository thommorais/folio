import { Link } from '@tanstack/react-router'
import { Card, CardHeader } from '@thom/ui/card'
import { StaggerItem } from '_/components/motion/stagger'
import { entities, type Entity } from '_/app/counts'

const labels: Record<Entity, string> = {
	tickets: 'Tickets',
	plans: 'Plans',
	todos: 'Todos',
	journal: 'Journal',
}

const routes: Record<Entity, string> = {
	tickets: '/$client/$domain/$slug/tickets',
	plans: '/$client/$domain/$slug/plans',
	todos: '/$client/$domain/$slug/todos',
	journal: '/$client/$domain/$slug/journal',
}

type Props = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

export const ProjectNav = ({ client, domain, slug }: Props) => (
	<nav aria-label='Project' className='grid grid-cols-4 gap-2 sm:gap-4'>
		{entities.map((entity, index) => (
			<StaggerItem key={entity} index={index}>
				<Link to={routes[entity]} params={{ client, domain, slug }} className='block'>
					<Card interactive>
						<CardHeader className='p-3 sm:p-4'>
							<span className='truncate text-sm'>{labels[entity]}</span>
						</CardHeader>
					</Card>
				</Link>
			</StaggerItem>
		))}
	</nav>
)
