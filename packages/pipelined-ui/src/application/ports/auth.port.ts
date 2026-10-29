import type { Credentials } from '../../domain/services/auth.service'
import type { WidgetUser } from '../../domain/value-objects/user.vo'

export type AuthResult =
	| { readonly ok: true; readonly user: WidgetUser }
	| { readonly ok: false; readonly error: string }

export type AuthPort = {
	signIn: (credentials: Credentials) => Promise<AuthResult>
	/** Returns the user restored from a previous session, if any. */
	restore: () => Promise<WidgetUser | null>
	signOut: () => Promise<void>
}
