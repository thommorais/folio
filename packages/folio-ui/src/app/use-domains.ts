import { useLiveCollection } from '@thom/pb/realtime'
import type { Domain } from '@thom/folio-domain/core/domain/domain'
import type { DomainFilter } from '@thom/folio-domain/core/ports/domains'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { toAsyncState } from './realtime/live-state'

type DomainsState =
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly domains: readonly Domain[] }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useDomains = (filter: DomainFilter = {}, skip = false): DomainsState => {
	const { live } = useContainer()
	const state = toAsyncState(useLiveCollection(live.domains.source, { ...live.domains.options(filter), skip }).state)

	return state.status === Status.Ready ? { status: Status.Ready, domains: state.data } : state
}

export { useDomains }
