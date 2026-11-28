import type { AuthorId } from '../value-objects/author.vo'

type CorrectionId = string

type CorrectionStatus = 'pending' | 'accepted' | 'dismissed'

type Correction = {
	readonly id: CorrectionId
	/** Null when the author's account was deleted; the correction survives. */
	readonly author: AuthorId | null
	readonly content: string
	readonly status: CorrectionStatus
	readonly timestamp: number
}

type CorrectionDraft = {
	readonly id: CorrectionId
	readonly author: AuthorId | null
	readonly content: string
	readonly timestamp: number
}

const createCorrection = ({ id, author, content, timestamp }: CorrectionDraft): Correction => ({
	id,
	author,
	content,
	status: 'pending',
	timestamp,
})

const setCorrectionStatus = (correction: Correction, status: CorrectionStatus): Correction => ({
	...correction,
	status,
})

const isCorrection = (value: unknown): value is Correction => {
	if (typeof value !== 'object' || value === null) return false

	const candidate = value as Record<string, unknown>

	return (
		typeof candidate.id === 'string' &&
		(typeof candidate.author === 'string' || candidate.author === null) &&
		typeof candidate.content === 'string' &&
		typeof candidate.timestamp === 'number' &&
		(candidate.status === 'pending' || candidate.status === 'accepted' || candidate.status === 'dismissed')
	)
}

export { createCorrection, isCorrection, setCorrectionStatus }
export type { Correction, CorrectionDraft, CorrectionId, CorrectionStatus }
