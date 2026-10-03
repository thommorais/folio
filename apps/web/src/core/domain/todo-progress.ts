import type { Issue } from './issue'

export type Progress = {
	readonly done: number
	readonly total: number
}

export const todoProgress = (todos: readonly Issue[]): Progress => {
	const counted = todos.filter(todo => todo.status !== 'cancelled')

	return { done: counted.filter(todo => todo.status === 'done').length, total: counted.length }
}

export const progressLabel = ({ done, total }: Progress): string | undefined =>
	total === 0 ? undefined : `${done} of ${total} done`
