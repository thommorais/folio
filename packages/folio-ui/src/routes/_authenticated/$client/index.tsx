import { createFileRoute, Link, Navigate, useParams } from '@tanstack/react-router'
import { Card, CardDescription, CardHeader, CardTitle } from '@thom/ui/card'
import { StaggerItem } from '@thom/folio-ui/components/motion/stagger'
import { useClient } from '@thom/folio-ui/app/use-client'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import { useDomains } from '@thom/folio-ui/app/use-domains'
import { Status } from '@thom/folio-domain/lib/async-status'
import { LoadError } from '@thom/folio-ui/components/load-error'

const ClientPage = () => {
	const { client: slug } = useParams({ from: '/_authenticated/$client/' })
	const client = useClient(slug)
	const state = useDomains(
		client.status === Status.Ready ? { clientId: client.client.id } : undefined,
		client.status !== Status.Ready,
	)

	if (client.status === Status.Failed) return <LoadError message={client.message} />
	if (client.status === Status.Gone) {
		return (
			<RecordGone title={client.title}>
				<Link to='/' className='text-sm underline'>
					Back to clients
				</Link>
			</RecordGone>
		)
	}

	const onlyDomain = state.status === Status.Ready && state.domains.length === 1 ? state.domains[0] : undefined
	if (onlyDomain) {
		return <Navigate to='/$client/$domain' params={{ client: slug, domain: onlyDomain.slug }} replace />
	}

	return (
		<div className='space-y-6'>
			<div className='space-y-1'>
				<h1 className='font-serif text-3xl'>{client.status === Status.Ready ? client.client.name : slug}</h1>
				{client.status === Status.Ready && client.client.descr && (
					<p className='text-dim text-sm'>{client.client.descr}</p>
				)}
			</div>

			{state.status === Status.Failed && <LoadError message={state.message} />}

			{state.status === Status.Ready && state.domains.length === 0 && (
				<p className='text-dim text-sm'>No domains in this client yet.</p>
			)}

			{state.status === Status.Ready && state.domains.length > 0 && (
				<div className='grid gap-4 sm:grid-cols-2'>
					{state.domains.map((domain, index) => (
						<StaggerItem key={domain.id} index={index}>
							<Link to='/$client/$domain' params={{ client: slug, domain: domain.slug }} className='block'>
								<Card interactive>
									<CardHeader>
										<CardTitle>{domain.name}</CardTitle>

										<CardDescription>{domain.descr || 'No description.'}</CardDescription>

										<div className='text-dimmer flex items-center gap-2 pt-2 text-xs'>
											<span>{domain.slug}</span>
											<span>&middot;</span>
											<span>
												{domain.members.length} {domain.members.length === 1 ? 'member' : 'members'}
											</span>
										</div>
									</CardHeader>
								</Card>
							</Link>
						</StaggerItem>
					))}
				</div>
			)}
		</div>
	)
}

export const Route = createFileRoute('/_authenticated/$client/')({
	component: ClientPage,
})
