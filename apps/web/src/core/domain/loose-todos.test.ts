import { describe, expect, it } from 'vitest'
import { anIssue } from '_/test/records'
import type { IssueId } from './issue'
import { looseTodos } from './loose-todos'
import type { PlanId } from './plan'

const todo = (id: string, over: Parameters<typeof anIssue>[1] = {}) => anIssue(id, { kind: 'todo', ...over })
const ticket = (id: string) => anIssue(id, { kind: 'ticket' })
const ids = (issues: readonly { id: string }[]) => issues.map(issue => issue.id)

describe('looseTodos', () => {
	it('keeps a todo with no parent and no plan', () => {
		const a = todo('a')

		expect(ids(looseTodos([a], [a], []))).toEqual(['a'])
	})

	it('drops a todo under a ticket', () => {
		const a = todo('a', { parentId: 'k' as IssueId })

		expect(looseTodos([a], [a], [ticket('k')])).toEqual([])
	})

	it('drops a todo in a plan', () => {
		const a = todo('a', { planId: 'p' as PlanId })

		expect(looseTodos([a], [a], [])).toEqual([])
	})

	it('drops a todo in a plan even when it also has a todo parent', () => {
		const parent = todo('parent')
		const a = todo('a', { parentId: parent.id, planId: 'p' as PlanId })

		expect(ids(looseTodos([parent, a], [parent, a], []))).toEqual(['parent'])
	})

	it('keeps a child whose todo parent is itself loose', () => {
		const parent = todo('parent')
		const child = todo('child', { parentId: parent.id })

		expect(ids(looseTodos([parent, child], [parent, child], []))).toEqual(['parent', 'child'])
	})

	it('drops a child whose todo parent sits under a ticket', () => {
		const parent = todo('parent', { parentId: 'k' as IssueId })
		const child = todo('child', { parentId: parent.id })

		expect(looseTodos([parent, child], [parent, child], [ticket('k')])).toEqual([])
	})

	it('drops a child whose todo parent is in a plan, however deep', () => {
		const root = todo('root', { planId: 'p' as PlanId })
		const mid = todo('mid', { parentId: root.id })
		const leaf = todo('leaf', { parentId: mid.id })
		const all = [root, mid, leaf]

		expect(looseTodos(all, all, [])).toEqual([])
	})

	it('finds the chain through todos that a filter left out of the list', () => {
		const root = todo('root', { planId: 'p' as PlanId })
		const child = todo('child', { parentId: root.id })

		expect(looseTodos([child], [root, child], [])).toEqual([])
	})

	it('treats a parent it cannot place as an anchor, so an orphan is not shown as loose', () => {
		const a = todo('a', { parentId: 'archived-ticket' as IssueId })

		expect(looseTodos([a], [a], [])).toEqual([])
	})

	it('survives a parent cycle', () => {
		const a = todo('a', { parentId: 'b' as IssueId })
		const b = todo('b', { parentId: 'a' as IssueId })

		expect(ids(looseTodos([a, b], [a, b], []))).toEqual(['a', 'b'])
	})
})
