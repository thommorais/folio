import { useCallback, useSyncExternalStore } from 'react'
import type { Session } from '@thom/folio-domain/core/domain/session'
import { userOf } from '@thom/folio-domain/core/domain/session'
import type { Credentials } from '@thom/folio-domain/core/ports/auth'
import { useContainer } from './container'

const useSession = (): Session => {
	const { auth } = useContainer()

	return useSyncExternalStore(auth.subscribe, auth.current, auth.current)
}

const useCurrentUser = () => userOf(useSession())

const useSignIn = () => {
	const { auth } = useContainer()

	return useCallback((credentials: Credentials) => auth.signIn(credentials), [auth])
}

const useSignOut = () => {
	const { auth } = useContainer()

	return useCallback(() => auth.signOut(), [auth])
}

export { useCurrentUser, useSession, useSignIn, useSignOut }
