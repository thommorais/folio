import type { SessionsError } from '@thom/desktop-core/ports/sessions'
import { ok, type Safe } from '@thom/safe-return'
import { createActor, fromPromise, waitFor } from 'xstate'
import { describe, expect, it } from 'vitest'
import { type SessionsData, sessionsMachine, type Target } from './sessions.machine'

const start = () =>
	createActor(
		sessionsMachine.provide({
			actors: {
				load: fromPromise<Safe<SessionsData, SessionsError>, Target | undefined>(async () =>
					ok({ sessions: [], detail: undefined }),
				),
			},
		}),
	).start()

describe('sessionsMachine', () => {
	it('drops the sessions of the previous project on a switch', async () => {
		const actor = start()
		actor.send({ type: 'LOAD', project: 'a', session: undefined })
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'LOAD', project: 'a', session: 'one' })
		expect(actor.getSnapshot().context.data).toBeDefined()
		actor.send({ type: 'LOAD', project: 'b', session: undefined })

		expect(actor.getSnapshot().context.data).toBeUndefined()
	})
})
