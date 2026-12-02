import { describe, expect, it } from 'vitest'
import { handoffOutcome } from './entry'

describe('handoffOutcome', () => {
	it('reads the outcome a handoff recorded', () => {
		expect(handoffOutcome({ outcome: 'failed', commit: 'abc' })).toBe('failed')
		expect(handoffOutcome({ outcome: 'succeeded' })).toBe('succeeded')
	})

	it('has none for an older handoff or a value it does not know', () => {
		expect(handoffOutcome({ commit: 'abc' })).toBeUndefined()
		expect(handoffOutcome({ outcome: 'done' })).toBeUndefined()
		expect(handoffOutcome(null)).toBeUndefined()
		expect(handoffOutcome('failed')).toBeUndefined()
	})
})
