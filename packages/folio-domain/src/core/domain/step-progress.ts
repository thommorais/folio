import type { Issue } from './issue'

type Progress = {
	readonly done: number
	readonly total: number
}

const stepProgress = (steps: readonly Issue[]): Progress => {
	const counted = steps.filter(step => step.status !== 'cancelled')

	return { done: counted.filter(step => step.status === 'done').length, total: counted.length }
}

const progressLabel = ({ done, total }: Progress): string | undefined =>
	total === 0 ? undefined : `${done} of ${total} done`

export { progressLabel, stepProgress }
export type { Progress }
