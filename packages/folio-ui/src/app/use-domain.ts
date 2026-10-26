import type { Domain } from '@thom/folio-domain/core/domain/domain'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useContainer } from './container'
import { useLiveRecord } from './realtime/use-live-record'

type DomainState =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly domain: Domain }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

const useDomain = (client: string | undefined, slug: string | undefined): DomainState => {
	const { domains, live } = useContainer()

	const state = useLiveRecord<Domain>({
		load: () => domains.get(client ?? '', slug ?? ''),
		live: { source: live.domains.source, options: id => live.domains.options({ id }) },
		titleOf: domain => domain.name,
		deps: [client, slug, domains],
		skip: !client || !slug,
	})

	return state.status === Status.Ready ? { status: Status.Ready, domain: state.data } : state
}

export { useDomain }
