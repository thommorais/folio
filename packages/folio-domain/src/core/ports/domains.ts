import type { Result } from '@thom/folio-domain/lib/result'
import type { Domain } from '../domain/domain'

type DomainFilter = {
	readonly id?: string
	readonly clientId?: string
	readonly search?: string
	readonly limit?: number
	readonly offset?: number
}

type DomainsPort = {
	readonly list: (filter?: DomainFilter) => Promise<Result<readonly Domain[]>>
	// A domain slug is unique within its client, so both halves address one.
	readonly get: (client: string, ref: string) => Promise<Result<Domain>>
}

export type { DomainFilter, DomainsPort }
