import { describe, expect, it, vi } from 'vitest'
import type { Invoke } from './invoke'
import { createTauriSessions } from './sessions'

const session = {
	id: 's1',
	source_session_id: 'abc',
	agent: 'codex',
	title: 'Build retry',
	ticket: null,
	git_branch: 'main',
	model: 'gpt-test',
	started_at: '2026-12-30T10:00:00Z',
	ended_at: null,
	status: 'live',
	event_count: 1,
	capture: 'live capture',
}

const answering = (value: unknown) => vi.fn().mockResolvedValue(value)

describe('createTauriSessions', () => {
	it('maps the listed sessions', async () => {
		const invoke = answering([session])

		const result = await createTauriSessions(invoke as unknown as Invoke).list('acme')

		expect(invoke).toHaveBeenCalledWith('list_sessions', { project: 'acme' })
		expect(result.success && result.data[0]).toMatchObject({
			sourceId: 'abc',
			branch: 'main',
			ticket: undefined,
			startedAt: new Date('2026-12-30T10:00:00Z'),
			endedAt: undefined,
			status: 'live',
			eventCount: 1,
			capture: 'live capture',
		})
	})

	it('maps the events of a session', async () => {
		const invoke = answering({
			session,
			events: [
				{
					seq: 1,
					kind: 'message',
					actor: 'user',
					at: '2026-12-30T10:00:01Z',
					payload: { role: 'user', text: 'hi' },
					sidechain: true,
				},
			],
		})

		const result = await createTauriSessions(invoke as unknown as Invoke).get('acme', 'abc')

		expect(invoke).toHaveBeenCalledWith('show_session', { project: 'acme', reference: 'abc' })
		expect(result.success && result.data.events[0]).toMatchObject({
			seq: 1,
			kind: 'message',
			payload: { role: 'user', text: 'hi' },
			sidechain: true,
		})
	})

	it('reports a missing ticket on attach as not found', async () => {
		const invoke = vi.fn().mockRejectedValue('not found: ticket nope')

		const result = await createTauriSessions(invoke as unknown as Invoke).attach('acme', 'abc', 'nope')

		expect(invoke).toHaveBeenCalledWith('attach_session', { project: 'acme', reference: 'abc', ticket: 'nope' })
		expect(result).toMatchObject({ success: false, error: 'not-found' })
	})
})
