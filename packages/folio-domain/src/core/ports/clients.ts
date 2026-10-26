import type { Result } from '@thom/folio-domain/lib/result'
import type { Client } from '../domain/client'

type ClientFilter = {
	readonly id?: string
	readonly search?: string
	readonly limit?: number
	readonly offset?: number
}

type ClientsPort = {
	readonly list: (filter?: ClientFilter) => Promise<Result<readonly Client[]>>
	readonly get: (ref: string) => Promise<Result<Client>>
}

export type { ClientFilter, ClientsPort }
