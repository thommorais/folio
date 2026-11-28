import type { WidgetUser } from './user.vo'

/** `pending` covers an in-flight sign-in; failures surface through `error`. */
export type AuthStatus = 'idle' | 'pending'

export type AuthSession = {
	readonly user: WidgetUser | null
	readonly status: AuthStatus
	readonly error: string | null
}

export const createInitialAuthSession = (): AuthSession => ({
	user: null,
	status: 'idle',
	error: null,
})

export const isAuthenticated = (session: AuthSession): boolean => session.user !== null

export const setAuthPending = (session: AuthSession): AuthSession => ({
	...session,
	status: 'pending',
	error: null,
})

export const authenticate = (session: AuthSession, user: WidgetUser): AuthSession => ({
	...session,
	user,
	status: 'idle',
	error: null,
})

export const setAuthError = (error: string): AuthSession => ({
	user: null,
	status: 'idle',
	error,
})

export const signOut = (): AuthSession => createInitialAuthSession()
