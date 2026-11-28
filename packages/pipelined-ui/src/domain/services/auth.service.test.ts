import { describe, expect, it } from 'vitest'
import { validateCredentials } from './auth.service'

describe('validateCredentials', () => {
	it('accepts a well-formed email and password', () => {
		expect(validateCredentials({ email: 'ada@example.com', password: 'hunter22' })).toEqual({ ok: true })
	})

	it('trims surrounding whitespace before judging the email', () => {
		expect(validateCredentials({ email: '  ada@example.com  ', password: 'hunter22' })).toEqual({ ok: true })
	})

	it('rejects a missing email', () => {
		expect(validateCredentials({ email: '   ', password: 'hunter22' })).toEqual({
			ok: false,
			error: 'Enter your email.',
		})
	})

	it('rejects an email with no @', () => {
		expect(validateCredentials({ email: 'ada', password: 'hunter22' })).toEqual({
			ok: false,
			error: 'Enter a valid email.',
		})
	})

	it('rejects a missing password', () => {
		expect(validateCredentials({ email: 'ada@example.com', password: '' })).toEqual({
			ok: false,
			error: 'Enter your password.',
		})
	})

	it('reports the email problem first when both are empty', () => {
		expect(validateCredentials({ email: '', password: '' })).toEqual({ ok: false, error: 'Enter your email.' })
	})
})
