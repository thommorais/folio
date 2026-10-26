import type { Client } from '@thom/folio-domain/core/domain/client'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type ClientState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly client: Client }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useClient = (slug: string | undefined): ClientState => {
	const { clients, live } = useContainer()

	const state = useLiveRecord<Client>({
		load: () => clients.get(slug ?? ''),
		live: { source: live.clients.source, options: id => live.clients.options({ id }) },
		titleOf: client => client.name,
		deps: [slug, clients],
		skip: !slug,
	})

	return state.status === Status.Ready ? { status: Status.Ready, client: state.data } : state
}

export { useClient }
