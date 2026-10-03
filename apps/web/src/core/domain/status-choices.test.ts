import { describe, expect, it } from 'vitest'
import { anIssue } from '_/test/records'
import { statusChoices } from './status-choices'

const byStatus = (choices: ReturnType<typeof statusChoices>) => new Map(choices.map(choice => [choice.status, choice]))

describe('statusChoices', () => {
	it('offers every status and marks the current one', () => {
		const choices = statusChoices(anIssue('a', { status: 'in_progress' }))

		expect(choices.map(choice => choice.status)).toEqual(['open', 'in_progress', 'blocked', 'done', 'cancelled'])
		expect(choices.filter(choice => choice.current).map(choice => choice.status)).toEqual(['in_progress'])
	})

	it('allows every move on plain work', () => {
		const choices = statusChoices(anIssue('a', { status: 'open' }))

		expect(choices.every(choice => choice.disabled === undefined)).toBe(true)
	})

	it('allows reopening a done issue', () => {
		const choices = byStatus(statusChoices(anIssue('a', { status: 'done' })))

		expect(choices.get('open')?.disabled).toBeUndefined()
	})

	it('locks a cancelled issue, since it cannot be reopened', () => {
		const choices = statusChoices(anIssue('a', { status: 'cancelled' }))

		expect(choices.filter(choice => !choice.current).every(choice => choice.disabled !== undefined)).toBe(true)
	})

	it.each(['research', 'prototype', 'grilling', 'task'] as const)(
		'holds done and cancelled on an unanswered %s ticket',
		wayfinder => {
			const choices = byStatus(statusChoices(anIssue('a', { wayfinder })))

			expect(choices.get('done')?.disabled).toMatch(/answer/i)
			expect(choices.get('cancelled')?.disabled).toMatch(/answer/i)
			expect(choices.get('in_progress')?.disabled).toBeUndefined()
		},
	)

	it('lets an answered decision close', () => {
		const choices = byStatus(statusChoices(anIssue('a', { wayfinder: 'grilling', resolution: 'A graph.' })))

		expect(choices.get('done')?.disabled).toBeUndefined()
		expect(choices.get('cancelled')?.disabled).toBeUndefined()
	})

	it('treats a whitespace-only answer as none', () => {
		const choices = byStatus(statusChoices(anIssue('a', { wayfinder: 'research', resolution: '  ' })))

		expect(choices.get('done')?.disabled).toBeDefined()
	})

	it('lets a map close without an answer', () => {
		const choices = byStatus(statusChoices(anIssue('a', { wayfinder: 'map' })))

		expect(choices.get('done')?.disabled).toBeUndefined()
	})

	describe('a map', () => {
		const map = anIssue('m', { wayfinder: 'map' })

		it('holds done while a decision is open', () => {
			const choices = byStatus(statusChoices(map, { openDecisions: 2 }))

			expect(choices.get('done')?.disabled).toMatch(/2 decisions/)
		})

		it('says decision in the singular for one', () => {
			expect(byStatus(statusChoices(map, { openDecisions: 1 })).get('done')?.disabled).toMatch(/1 decision /)
		})

		it('lets it be cancelled with decisions open', () => {
			expect(byStatus(statusChoices(map, { openDecisions: 2 })).get('cancelled')?.disabled).toBeUndefined()
		})

		it('lets it be done once none are open', () => {
			expect(byStatus(statusChoices(map, { openDecisions: 0 })).get('done')?.disabled).toBeUndefined()
		})

		it('ignores the count for any other ticket', () => {
			expect(byStatus(statusChoices(anIssue('a'), { openDecisions: 3 })).get('done')?.disabled).toBeUndefined()
		})
	})

	describe('a ticket with an unresolved cycle', () => {
		const work = anIssue('w', { status: 'in_progress' })

		it('holds done and cancelled until the cycle is resolved', () => {
			const choices = byStatus(statusChoices(work, { unresolvedCycle: 2 }))

			expect(choices.get('done')?.disabled).toMatch(/cycle 2/)
			expect(choices.get('cancelled')?.disabled).toMatch(/cycle 2/)
		})

		it('leaves the open statuses alone', () => {
			const choices = byStatus(statusChoices(work, { unresolvedCycle: 2 }))

			expect(choices.get('blocked')?.disabled).toBeUndefined()
			expect(choices.get('open')?.disabled).toBeUndefined()
		})

		it('lets it close once the cycle is resolved', () => {
			expect(byStatus(statusChoices(work, {})).get('done')?.disabled).toBeUndefined()
		})

		it('ignores the cycle on a todo, which has none', () => {
			const todo = anIssue('t', { kind: 'todo' })

			expect(byStatus(statusChoices(todo, { unresolvedCycle: 2 })).get('done')?.disabled).toBeUndefined()
		})

		it('names the missing answer first when a decision also has an open cycle', () => {
			const decision = anIssue('d', { wayfinder: 'research' })

			expect(byStatus(statusChoices(decision, { unresolvedCycle: 1 })).get('done')?.disabled).toMatch(/answer/i)
		})
	})
})
