import { describe, expect, it } from 'vitest'
import { anIssue } from '_/test/records'
import type { Cycle, CycleId } from './cycle'
import { canOpenCycle, currentCycle, nextPhase } from './cycle-actions'

const cycle = (ordinal: number, over: Partial<Cycle> = {}): Cycle =>
	({
		id: `c${ordinal}` as CycleId,
		projectId: 'p1',
		ticketId: 't1',
		ordinal,
		phase: 'plan',
		resolution: '',
		mapId: undefined,
		createdBy: undefined,
		createdAt: new Date('2026-01-01'),
		updatedAt: new Date('2026-01-01'),
		closedAt: undefined,
		...over,
	}) as Cycle

const closed = { closedAt: new Date('2026-01-02') }

describe('nextPhase', () => {
	it.each([
		['plan', 'do'],
		['do', 'check'],
		['check', 'act'],
	] as const)('moves %s to %s', (phase, next) => {
		expect(nextPhase(cycle(1, { phase }))).toBe(next)
	})

	it('has nowhere to go from act, where the cycle is resolved instead', () => {
		expect(nextPhase(cycle(1, { phase: 'act' }))).toBeUndefined()
	})

	it('has nowhere to go once resolved', () => {
		expect(nextPhase(cycle(1, { phase: 'do', ...closed }))).toBeUndefined()
	})
})

describe('currentCycle', () => {
	it('is the highest ordinal', () => {
		expect(currentCycle([cycle(1), cycle(3), cycle(2)])?.ordinal).toBe(3)
	})

	it('is nothing when there are no cycles', () => {
		expect(currentCycle([])).toBeUndefined()
	})
})

describe('canOpenCycle', () => {
	it('allows the first cycle on plain work', () => {
		expect(canOpenCycle(anIssue('a'), [])).toBe(true)
	})

	it('allows the next cycle once the current one is resolved', () => {
		expect(canOpenCycle(anIssue('a'), [cycle(1, closed)])).toBe(true)
	})

	it('refuses while a cycle is still open', () => {
		expect(canOpenCycle(anIssue('a'), [cycle(1, closed), cycle(2)])).toBe(false)
	})

	it.each(['done', 'cancelled'] as const)('refuses on a %s ticket', status => {
		expect(canOpenCycle(anIssue('a', { status }), [])).toBe(false)
	})

	it('allows a map to own a cycle', () => {
		expect(canOpenCycle(anIssue('a', { wayfinder: 'map' }), [])).toBe(true)
	})

	it.each(['research', 'prototype', 'grilling', 'task'] as const)('refuses on a %s ticket, which is part of a plan', wayfinder => {
		expect(canOpenCycle(anIssue('a', { wayfinder }), [])).toBe(false)
	})
})
