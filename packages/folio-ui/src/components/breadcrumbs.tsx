import { Breadcrumbs as Trail } from '@journ/bloom/breadcrumbs'
import { Link, useMatches, useParams } from '@tanstack/react-router'
import { House } from 'lucide-react'
import { Fragment } from 'react'
import { useClient } from '@thom/folio-ui/app/use-client'
import { useDomain } from '@thom/folio-ui/app/use-domain'
import { useEntry } from '@thom/folio-ui/app/use-entry'

import { usePlan } from '@thom/folio-ui/app/use-plan'
import { useIssue } from '@thom/folio-ui/app/use-issue'
import { Status } from '@thom/folio-domain/lib/async-status'
import { collapseCrumbs } from './collapse-crumbs'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const sectionLabels: Record<string, string> = {
	tickets: 'Tickets',
	plans: 'Plans',
	journal: 'Journal',
}

type Crumb = {
	readonly key: string
	readonly label: React.ReactNode
	readonly title: string
	readonly to?: string
	readonly params?: Record<string, string>
}

// A record's title only exists after its fetch resolves, so a leaf crumb falls
// back to the slug already in the URL rather than collapsing the trail.
const useLeafLabel = (project: string | undefined, params: LeafParams) => {
	const issueSlug = params.ticket
	const issue = useIssue(useProjectRef(project ?? ''), issueSlug ?? '')
	const entry = useEntry(useProjectRef(project ?? ''), params.entry ?? '')
	const plan = usePlan(useProjectRef(project ?? ''), params.plan)

	if (project === undefined) return undefined

	if (issueSlug !== undefined) {
		return issue.status === Status.Ready ? issue.issue.title : issueSlug
	}
	if (params.entry !== undefined) {
		return entry.status === Status.Ready ? entry.entry.title : params.entry
	}
	// A plan is addressed by id, which would read as noise in the trail, so it
	// waits for the title rather than falling back to the URL.
	if (params.plan !== undefined) {
		return plan.status === Status.Ready ? plan.plan.title : undefined
	}

	return undefined
}

type LeafParams = {
	readonly ticket: string | undefined
	readonly entry: string | undefined
	readonly plan: string | undefined
}

const Breadcrumbs = () => {
	const matches = useMatches()
	const params = useParams({ strict: false })
	const client = typeof params.client === 'string' ? params.client : undefined
	const domain = typeof params.domain === 'string' ? params.domain : undefined
	const slug = typeof params.slug === 'string' ? params.slug : undefined
	const leaf: LeafParams = {
		ticket: typeof params.ticket === 'string' ? params.ticket : undefined,
		entry: typeof params.entry === 'string' ? params.entry : undefined,
		plan: typeof params.plan === 'string' ? params.plan : undefined,
	}
	const leafLabel = useLeafLabel(slug, leaf)
	const clientRecord = useClient(client)
	const domainRecord = useDomain(client, domain)

	const routeId = matches.at(-1)?.routeId ?? ''
	const section = Object.keys(sectionLabels).find(name => routeId.includes(`/$slug/${name}`))

	const crumbs: Crumb[] = [{ key: 'root', label: <House size={14} aria-label='Clients' />, title: 'Clients', to: '/' }]

	if (client !== undefined) {
		const label = clientRecord.status === Status.Ready ? clientRecord.client.name : client
		crumbs.push({ key: 'client', label, title: label, to: '/$client', params: { client } })
	}

	if (client !== undefined && domain !== undefined) {
		const label = domainRecord.status === Status.Ready ? domainRecord.domain.name : domain
		crumbs.push({
			key: 'domain',
			label,
			title: label,
			to: '/$client/$domain',
			params: { client, domain },
		})
	}

	if (client !== undefined && domain !== undefined && slug !== undefined) {
		crumbs.push({
			key: 'project',
			label: slug,
			title: slug,
			to: '/$client/$domain/$slug',
			params: { client, domain, slug },
		})
	}

	if (section !== undefined && client !== undefined && domain !== undefined && slug !== undefined) {
		crumbs.push({
			key: 'section',
			label: sectionLabels[section] as string,
			title: sectionLabels[section] as string,
			to: `/$client/$domain/$slug/${section}`,
			params: { client, domain, slug },
		})
	}

	if (leafLabel !== undefined) {
		crumbs.push({ key: 'leaf', label: leafLabel, title: leafLabel })
	}

	return (
		<Trail.Root className='min-w-0'>
			<Trail.List className='text-dim flex-nowrap gap-2 text-xs tracking-widest uppercase'>
				{collapseCrumbs(crumbs).map((crumb, index, shown) => {
					const isLast = index === shown.length - 1

					return (
						<Fragment key={crumb.key}>
							{index > 0 && <Trail.Slash className='opacity-100 select-none' />}

							<Trail.Item className='min-w-0'>
								{isLast || crumb.to === undefined ? (
									<Trail.Page className='text-foreground truncate font-normal'>{crumb.label}</Trail.Page>
								) : (
									<Link
										to={crumb.to}
										params={crumb.params}
										title={crumb.title}
										className='hover:text-foreground flex shrink-0 items-center transition-colors'
									>
										{crumb.label}
									</Link>
								)}
							</Trail.Item>
						</Fragment>
					)
				})}
			</Trail.List>
		</Trail.Root>
	)
}

export { Breadcrumbs }
