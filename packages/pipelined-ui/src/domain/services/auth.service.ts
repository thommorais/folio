export type Credentials = {
	readonly email: string
	readonly password: string
}

export type CredentialsCheck = { readonly ok: true } | { readonly ok: false; readonly error: string }

/**
 * Deliberately loose: the server is the real authority on whether an address
 * exists, so this only catches the obvious typo before a round trip.
 */
const looksLikeEmail = (email: string): boolean => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)

export const validateCredentials = ({ email, password }: Credentials): CredentialsCheck => {
	const trimmed = email.trim()

	if (!trimmed) return { ok: false, error: 'Enter your email.' }
	if (!looksLikeEmail(trimmed)) return { ok: false, error: 'Enter a valid email.' }
	if (!password) return { ok: false, error: 'Enter your password.' }

	return { ok: true }
}
