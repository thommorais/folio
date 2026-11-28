import PocketBase from 'pocketbase'
import type { AuthPort, AuthResult } from '../../application/ports/auth.port'
import type { Credentials } from '../../domain/services/auth.service'
import type { WidgetUser } from '../../domain/value-objects/user.vo'

const DEFAULT_COLLECTION = 'users'

/** The subset of a PocketBase auth record this adapter reads. */
type AuthRecord = {
	readonly id: string
	readonly email?: string
	readonly name?: string
	readonly avatar?: string
}

type PocketBaseAuthConfig = {
	/** Base URL of the PocketBase instance, e.g. `http://127.0.0.1:8090`. */
	readonly baseUrl: string
	/** Auth collection to sign in against. Defaults to `users`. */
	readonly collection?: string
	/**
	 * Share the client with the sync adapter so both read the same authStore and
	 * every synced write carries the signed-in user's token.
	 */
	readonly client?: PocketBase
}

/**
 * PocketBase treats an auth record's `name` as optional, so fall back to the
 * local part of the email rather than showing a blank author on every comment.
 */
const toUser = (record: AuthRecord): WidgetUser => ({
	id: record.id,
	name: record.name?.trim() || record.email?.split('@')[0] || 'Anonymous',
	...(record.avatar ? { avatarUrl: record.avatar } : {}),
})

const createPocketBaseAuthAdapter = ({
	baseUrl,
	collection = DEFAULT_COLLECTION,
	client = new PocketBase(baseUrl),
}: PocketBaseAuthConfig): AuthPort => {
	// The SDK persists the token itself, so there is no separate session store.
	const auth = () => client.collection(collection)

	return {
		signIn: async ({ email, password }: Credentials): Promise<AuthResult> => {
			try {
				const { record } = await auth().authWithPassword(email.trim(), password)
				return { ok: true, user: toUser(record as AuthRecord) }
			} catch (error) {
				// A 400 is a rejected credential; anything else is the network or
				// the server being unreachable, which deserves a different message.
				const status = (error as { status?: number }).status
				return status === 400
					? { ok: false, error: 'That email and password did not match.' }
					: { ok: false, error: 'Could not reach the server. Check your connection.' }
			}
		},

		restore: async (): Promise<WidgetUser | null> => {
			if (!client.authStore.isValid || !client.authStore.record) return null

			try {
				// A stored token may have been revoked, so let the server decide.
				const { record } = await auth().authRefresh()
				return toUser(record as AuthRecord)
			} catch (error) {
				const status = (error as { status?: number }).status
				if (status === 401 || status === 403) {
					client.authStore.clear()
					return null
				}

				// Offline: keep the session rather than signing the user out over a
				// flaky network, and let the next request fail on its own terms.
				return toUser(client.authStore.record as AuthRecord)
			}
		},

		signOut: async (): Promise<void> => client.authStore.clear(),
	}
}

export { createPocketBaseAuthAdapter }
export type { PocketBaseAuthConfig }
