import type { IdPort } from '../../application/ports/id.port'

export const createCryptoIdAdapter = (): IdPort => ({
	next: () => crypto.randomUUID(),
})
