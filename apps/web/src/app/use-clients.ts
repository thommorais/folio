import { Status as LiveStatus, useLiveCollection } from '@thom/pb/realtime'
import type { Client } from '_/core/domain/client'
import type { ClientFilter } from '_/core/ports/clients'
import { Status } from '_/lib/async-status'
import { useContainer } from './container'

type ClientsState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly clients: readonly Client[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useClients = (filter: ClientFilter = {}): ClientsState => {
	const { live } = useContainer()
	const { state } = useLiveCollection(live.clients.source, live.clients.options(filter))

	if (state.status === LiveStatus.Ready) return { status: Status.Ready, clients: state.items }
	if (state.status === LiveStatus.Failed) return { status: Status.Failed, message: state.message }

	return { status: Status.Loading }
}

export { useClients }
