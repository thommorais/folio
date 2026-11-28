import type { AuthPort, AuthResult } from '../../application/ports/auth.port'
import type { Credentials } from '../../domain/services/auth.service'
import type { WidgetUser } from '../../domain/value-objects/user.vo'

const SESSION_KEY = 'pipelined:auth-session'

/**
 * Stands in for a real backend: any well-formed credentials succeed and the
 * resulting user is kept in localStorage. Swap this adapter for an HTTP one
 * without touching the component or the domain.
 */
export const createStubAuthAdapter = (storageKey = SESSION_KEY): AuthPort => {
	const read = (): WidgetUser | null => {
		try {
			const raw = localStorage.getItem(storageKey)
			return raw ? (JSON.parse(raw) as WidgetUser) : null
		} catch (error) {
			console.warn('[pipelined] could not read the stored session', error)
			return null
		}
	}

	const write = (user: WidgetUser | null): void => {
		try {
			if (user) localStorage.setItem(storageKey, JSON.stringify(user))
			else localStorage.removeItem(storageKey)
		} catch (error) {
			console.warn('[pipelined] could not persist the session', error)
		}
	}

	return {
		signIn: async ({ email }: Credentials): Promise<AuthResult> => {
			const user: WidgetUser = { id: email.trim().toLowerCase(), name: email.trim().split('@')[0] ?? 'there' }
			write(user)
			return { ok: true, user }
		},

		restore: async () => read(),

		signOut: async () => write(null),
	}
}
