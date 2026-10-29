import { describe, expect, it } from 'vitest'
import {
	authenticate,
	createInitialAuthSession,
	isAuthenticated,
	setAuthError,
	setAuthPending,
	signOut,
} from './auth-session.vo'

const user = { id: 'u1', name: 'Ada' }

describe('createInitialAuthSession', () => {
	it('starts signed out, idle, and without an error', () => {
		const session = createInitialAuthSession()

		expect(session.user).toBeNull()
		expect(session.status).toBe('idle')
		expect(session.error).toBeNull()
	})
})

describe('isAuthenticated', () => {
	it('is false until a user is present', () => {
		expect(isAuthenticated(createInitialAuthSession())).toBe(false)
	})

	it('is true once authenticated', () => {
		expect(isAuthenticated(authenticate(createInitialAuthSession(), user))).toBe(true)
	})
})

describe('setAuthPending', () => {
	it('marks the request in flight and clears a previous error', () => {
		const failed = setAuthError('Wrong password')
		const pending = setAuthPending(failed)

		expect(pending.status).toBe('pending')
		expect(pending.error).toBeNull()
	})
})

describe('authenticate', () => {
	it('stores the user, returns to idle, and clears the error', () => {
		const session = authenticate(setAuthPending(createInitialAuthSession()), user)

		expect(session.user).toEqual(user)
		expect(session.status).toBe('idle')
		expect(session.error).toBeNull()
	})
})

describe('setAuthError', () => {
	it('records the message, drops any user, and returns to idle', () => {
		const session = setAuthError('Session expired')

		expect(session.error).toBe('Session expired')
		expect(session.user).toBeNull()
		expect(session.status).toBe('idle')
	})
})

describe('signOut', () => {
	it('resets back to the initial session', () => {
		expect(signOut()).toEqual(createInitialAuthSession())
	})
})
