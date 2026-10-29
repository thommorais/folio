import type { AuthorId } from '../value-objects/author.vo'
import type { PinAnchor } from '../value-objects/pin-anchor.vo'
import type { Correction, CorrectionDraft } from './correction.entity'
import { createCorrection, isCorrection, setCorrectionStatus } from './correction.entity'

type DocId = string

type Doc = {
	readonly id: DocId
	readonly anchor: PinAnchor
	/** Null when the author's account was deleted; the doc survives. */
	readonly author: AuthorId | null
	readonly content: string
	readonly corrections: ReadonlyArray<Correction>
	readonly createdAt: number
}

type DocDraft = {
	readonly id: DocId
	readonly anchor: PinAnchor
	readonly author: AuthorId | null
	readonly content: string
	readonly createdAt: number
}

const createDoc = ({ id, anchor, author, content, createdAt }: DocDraft): Doc => ({
	id,
	anchor,
	author,
	content,
	corrections: [],
	createdAt,
})

const appendCorrection = (doc: Doc, draft: CorrectionDraft): Doc => ({
	...doc,
	corrections: [...doc.corrections, createCorrection(draft)],
})

const removeCorrection = (doc: Doc, correctionId: string): Doc => ({
	...doc,
	corrections: doc.corrections.filter(correction => correction.id !== correctionId),
})

const setCorrectionStatusOn = (doc: Doc, correctionId: string, status: 'accepted' | 'dismissed'): Doc => ({
	...doc,
	corrections: doc.corrections.map(correction =>
		correction.id === correctionId ? setCorrectionStatus(correction, status) : correction,
	),
})

const isOnPage = (doc: Doc, page: string): boolean => doc.anchor.page === page

const isDoc = (value: unknown): value is Doc => {
	if (typeof value !== 'object' || value === null) return false

	const candidate = value as Record<string, unknown>
	const anchor = candidate.anchor as Record<string, unknown> | null | undefined
	const ratio = anchor?.offsetRatio as Record<string, unknown> | undefined

	return (
		typeof candidate.id === 'string' &&
		(typeof candidate.author === 'string' || candidate.author === null) &&
		typeof candidate.content === 'string' &&
		typeof candidate.createdAt === 'number' &&
		Array.isArray(candidate.corrections) &&
		candidate.corrections.every(isCorrection) &&
		typeof anchor === 'object' &&
		anchor !== null &&
		typeof anchor.xpath === 'string' &&
		typeof anchor.page === 'string' &&
		typeof ratio?.x === 'number' &&
		typeof ratio?.y === 'number'
	)
}

export { appendCorrection, createDoc, isDoc, isOnPage, removeCorrection, setCorrectionStatusOn }
export type { Doc, DocDraft, DocId }
