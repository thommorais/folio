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
})
