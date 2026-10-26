import { useLiveCollection } from '@thom/pb/realtime'
import type { Client } from '@thom/folio-domain/core/domain/client'
import type { ClientFilter } from '@thom/folio-domain/core/ports/clients'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { toAsyncState } from './realtime/live-state'

type ClientsState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly clients: readonly Client[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useClients = (filter: ClientFilter = {}): ClientsState => {
	const { live } = useContainer()
	const state = toAsyncState(useLiveCollection(live.clients.source, live.clients.options(filter)).state)

	return state.status === Status.Ready ? { status: Status.Ready, clients: state.data } : state
}

export { useClients }
