import PocketBase from 'pocketbase'
import type { DirectoryEntry, DirectoryPort } from '../../application/ports/directory.port'

type PocketBaseDirectoryConfig = {
	/** Base URL of the PocketBase instance; ignored when a client is supplied. */
	readonly baseUrl?: string
	/** Share the client with the auth adapter so the request carries its token. */
	readonly client?: PocketBase
	readonly path?: string
}

type MembersResponse = { members?: unknown }

/** A page is `host/path`; the endpoint resolves the team from the host. */
const hostOf = (page: string): string => page.split('/')[0]?.toLowerCase() ?? ''

const isEntry = (value: unknown): value is DirectoryEntry => {
	if (typeof value !== 'object' || value === null) return false

	const candidate = value as Record<string, unknown>
	return typeof candidate.id === 'string' && typeof candidate.name === 'string'
}

/**
 * Resolves display names through the team directory endpoint.
 *
 * The backend's `users` collection hides every record but the caller's own, so
 * expanding an author relation returns nothing for a teammate. The endpoint
 * reads users server-side, gated on the caller belonging to the team.
 */
const createPocketBaseDirectoryAdapter = ({
	baseUrl,
	client = new PocketBase(baseUrl),
	path = '/api/teams/members',
}: PocketBaseDirectoryConfig): DirectoryPort => ({
	load: async (page: string): Promise<ReadonlyArray<DirectoryEntry>> => {
		try {
			const response = (await client.send(path, {
				method: 'GET',
				query: { host: hostOf(page) },
			})) as MembersResponse

			return Array.isArray(response.members) ? response.members.filter(isEntry) : []
		} catch {
			// A refused or unknown directory leaves names unresolved, which reads
			// as "Unknown" — never a broken widget.
			return []
		}
	},
})

export { createPocketBaseDirectoryAdapter }
export type { PocketBaseDirectoryConfig }
