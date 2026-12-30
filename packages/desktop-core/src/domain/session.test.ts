import { describe, expect, it } from 'vitest'
import { durationOf, type SessionEvent, timelineOf } from './session'

const event = (seq: number, kind: string, payload: Record<string, unknown> = {}, sidechain = false): SessionEvent => ({
	seq,
	kind,
	actor: 'agent',
	at: new Date('2026-12-30T10:00:00Z'),
	payload,
	sidechain,
})

describe('timelineOf', () => {
	it('keeps what a reader needs and drops the bookkeeping events', () => {
		const timeline = timelineOf([
			event(1, 'session.start'),
			event(2, 'turn.start'),
			event(3, 'message', { role: 'user', text: 'Add a retry' }),
			event(4, 'tool.call', { name: 'Bash', input: '{"command":"make"}' }),
			event(5, 'tool.result', { output: '"ok"', ok: false }),
			event(6, 'file.change', { path: '/a.rs', op: 'edit' }),
			event(7, 'snapshot', { files: [' M a.rs'] }),
			event(8, 'turn.end'),
		])

		expect(timeline.map(group => group.rows.map(row => row.type))).toEqual([
			['message', 'call', 'result', 'file', 'snapshot'],
		])
		expect(timeline[0]?.rows[0]).toMatchObject({ label: 'user', text: 'Add a retry' })
		expect(timeline[0]?.rows[2]).toMatchObject({ failed: true })
		expect(timeline[0]?.rows[3]).toMatchObject({ label: 'edit', text: '/a.rs' })
		expect(timeline[0]?.rows[4]).toMatchObject({ text: 'M a.rs' })
	})

	it('groups consecutive sidechain rows apart from the main thread', () => {
		const timeline = timelineOf([
			event(1, 'message', { role: 'assistant', text: 'main' }),
			event(2, 'message', { role: 'user', text: 'sub' }, true),
			event(3, 'message', { role: 'assistant', text: 'sub reply' }, true),
			event(4, 'message', { role: 'assistant', text: 'main again' }),
		])

		expect(timeline.map(group => [group.sidechain, group.rows.length])).toEqual([
			[false, 1],
			[true, 2],
			[false, 1],
		])
	})
})

describe('timelineOf snapshots', () => {
	it('places a snapshot after the turn it was taken for', () => {
		const timeline = timelineOf([
			event(1, 'message', { role: 'assistant', text: 'first' }),
			event(2, 'turn.end'),
			event(3, 'message', { role: 'assistant', text: 'second' }),
			event(4, 'snapshot', { files: ['a'], turn_seq: 2 }),
		])

		expect(timeline[0]?.rows.map(row => row.seq)).toEqual([1, 4, 3])
	})
})

describe('durationOf', () => {
	const at = (time: string) => new Date(`2026-12-30T${time}Z`)

	it('measures to the end, or to now while live', () => {
		expect(durationOf(at('10:00:00'), at('10:00:40'), at('12:00:00'))).toBe('40s')
		expect(durationOf(at('10:00:00'), at('10:07:00'), at('12:00:00'))).toBe('7m')
		expect(durationOf(at('10:00:00'), undefined, at('12:05:00'))).toBe('2h 5m')
	})
})
