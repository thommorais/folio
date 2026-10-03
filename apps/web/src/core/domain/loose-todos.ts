import type { Issue } from './issue'

const anchored = (todo: Issue, byId: ReadonlyMap<string, Issue>, tickets: ReadonlySet<string>): boolean => {
	const seen = new Set<string>()

	for (let current: Issue | undefined = todo; current !== undefined; ) {
		if (seen.has(current.id)) return false
		seen.add(current.id)

		if (current.planId !== undefined) return true
		if (current.parentId === undefined) return false
		if (tickets.has(current.parentId)) return true

		const next = byId.get(current.parentId)
		// A parent that is neither a known todo nor a known ticket is an
		// archived or unreachable ticket: the todo belongs to it, not to the
		// project at large.
		if (next === undefined) return true

		current = next
	}

	return false
}

export const looseTodos = (
	todos: readonly Issue[],
	everyTodo: readonly Issue[],
	tickets: readonly Issue[],
): readonly Issue[] => {
	const byId = new Map(everyTodo.map(todo => [todo.id as string, todo]))
	const ticketIds = new Set(tickets.map(ticket => ticket.id as string))

	return todos.filter(todo => !anchored(todo, byId, ticketIds))
}
