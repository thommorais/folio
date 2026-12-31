import type { Session, SessionEvent } from '@thom/desktop-core/domain/session'
import { SessionsError, type SessionsPort } from '@thom/desktop-core/ports/sessions'
import { err, ok } from '@thom/safe-return'
import { hoursBefore } from './clock'

const DEMO_SESSION: Session = {
	id: 'demo-session',
	sourceId: 'demo-session',
	agent: 'claude-code',
	title: 'Demo session',
	ticket: undefined,
	branch: 'demo',
	model: 'demo-model',
	startedAt: hoursBefore(3),
	endedAt: hoursBefore(2),
	status: 'ended',
	eventCount: 4,
	capture: 'live capture',
}

const demoEvent = (seq: number, kind: string, payload: Record<string, unknown>): SessionEvent => ({
	seq,
	kind,
	actor: 'agent',
	at: hoursBefore(3),
	payload,
	sidechain: false,
})

const DEMO_EVENTS: readonly SessionEvent[] = [
	demoEvent(1, 'message', { role: 'user', text: 'Add a retry to the demo client.' }),
	demoEvent(2, 'tool.call', { name: 'Edit', input: '{"file_path":"/demo/client.ts"}' }),
	demoEvent(3, 'file.change', { path: '/demo/client.ts', op: 'edit' }),
	demoEvent(4, 'message', { role: 'assistant', text: 'Added one retry.' }),
]

const createFixtureSessions = (seed: readonly Session[] = [DEMO_SESSION]): SessionsPort => {
	let sessions = seed
	const find = (reference: string) =>
		sessions.find(session => session.sourceId === reference || session.id === reference)

	return {
		list: async () => ok(sessions),
		get: async (_, reference) => {
			const session = find(reference)
			return session ? ok({ session, events: DEMO_EVENTS }) : err(SessionsError.NotFound)
		},
		attach: async (_, reference, ticket) => {
			const session = find(reference)
			if (session === undefined) return err(SessionsError.NotFound)
			const attached = { ...session, ticket }
			sessions = sessions.map(item => (item.id === session.id ? attached : item))
			return ok(attached)
		},
		summarize: async (_, reference) => {
			const session = find(reference)
			if (session === undefined) return err(SessionsError.NotFound)
			return session.ticket === undefined ? err(SessionsError.Invalid) : ok(undefined)
		},
	}
}

export { createFixtureSessions }
