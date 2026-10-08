import { ClientResponseError } from 'pocketbase'
import type { CurrentUser, Session } from '_/core/domain/session'
import { anonymous, authenticated } from '_/core/domain/session'
import { userId } from '_/core/domain/project'
import type { AuthError, AuthPort, Credentials, SignInResult } from '_/core/ports/auth'
import { memoLast } from '_/lib/memo-last'
import { getPocketBaseClient } from './client'

type AuthRecord = {
	id: string
	email?: string
	name?: string
	avatar?: string
	collectionId?: string
}

const toCurrentUser = (record: AuthRecord): CurrentUser => {
	const pb = getPocketBaseClient()

	return {
		id: userId(record.id),
		email: record.email ?? '',
		name: record.name ?? '',
		avatarUrl:
			record.avatar && record.collectionId
				? pb.files.getURL({ id: record.id, collectionId: record.collectionId }, record.avatar)
				: undefined,
	}
}

const toAuthError = (cause: unknown): AuthError => {
	if (cause instanceof ClientResponseError) {
		if (cause.status === 0) return { kind: 'network' }
		if (cause.status === 400) return { kind: 'invalid-credentials' }
		if (cause.status === 403) return { kind: 'unverified' }
		return { kind: 'unknown', message: cause.message }
	}
	return { kind: 'unknown', message: cause instanceof Error ? cause.message : 'Sign in failed' }
}

const createAuthAdapter = (): AuthPort => {
	const pb = getPocketBaseClient()

	// useSyncExternalStore compares by identity: a fresh object per read loops.
	const sessionOf = memoLast((key: string): Session =>
		key === '' ? anonymous : authenticated(toCurrentUser(pb.authStore.record as AuthRecord)),
	)

	const read = (): Session => {
		const record = pb.authStore.record

		return sessionOf(pb.authStore.isValid && record ? `${record.id}:${pb.authStore.token}` : '')
	}

	return {
		current: read,

		signIn: async ({ email, password }: Credentials): Promise<SignInResult> => {
			try {
				const result = await pb.collection('users').authWithPassword(email, password)
				return { ok: true, user: toCurrentUser(result.record as AuthRecord) }
			} catch (cause) {
				return { ok: false, error: toAuthError(cause) }
			}
		},

		signOut: () => {
			pb.authStore.clear()
		},

		subscribe: listener => pb.authStore.onChange(() => listener(read())),
	}
}

export { createAuthAdapter }
