import type { Issue } from './issue'

export type Progress = {
	readonly done: number
	readonly total: number
}

export const stepProgress = (steps: readonly Issue[]): Progress => {
	const counted = steps.filter(step => step.status !== 'cancelled')

	return { done: counted.filter(step => step.status === 'done').length, total: counted.length }
}

export const progressLabel = ({ done, total }: Progress): string | undefined =>
	total === 0 ? undefined : `${done} of ${total} done`
