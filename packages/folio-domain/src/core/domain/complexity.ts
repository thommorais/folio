import type { Issue } from './issue'

type Complexity = {
	readonly complexity: number
	readonly childComplexity: number
	readonly childCount: number
}

type Art = {
	readonly circles: number
	readonly noise: number
}

const IDLE_ART: Art = { circles: 83, noise: 0.205 }

const LARGEST_SIZE = 8

const clamp = (value: number, min: number, max: number): number => Math.min(max, Math.max(min, value))

const complexityOf = (ticket: Issue, children: readonly Issue[]): Complexity => ({
	complexity: ticket.size ?? 0,
	childComplexity: children.reduce((sum, child) => sum + (child.size ?? 0), 0),
	childCount: children.length,
})

const artOf = (ticket: Complexity | undefined): Art => {
	if (ticket === undefined) return IDLE_ART

	return {
		circles: clamp(24 + ticket.childCount * 6 + ticket.childComplexity * 2, 24, 160),
		noise: clamp(0.1 + (ticket.complexity / LARGEST_SIZE) * 0.35, 0.1, 0.45),
	}
}

export { artOf, complexityOf, IDLE_ART }
export type { Art, Complexity }
