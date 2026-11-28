import type { AuthorId } from '../value-objects/author.vo'

type MessageId = string

type ThreadMessage = {
	readonly id: MessageId
	/** Null when the author's account was deleted; the message survives. */
	readonly author: AuthorId | null
	readonly content: string
	readonly timestamp: number
}

type MessageDraft = {
	readonly id: MessageId
	readonly author: AuthorId | null
	readonly content: string
	readonly timestamp: number
}

const createMessage = ({ id, author, content, timestamp }: MessageDraft): ThreadMessage => ({
	id,
	author,
	content,
	timestamp,
})

const isThreadMessage = (value: unknown): value is ThreadMessage => {
	if (typeof value !== 'object' || value === null) return false

	const candidate = value as Record<string, unknown>

	return (
		typeof candidate.id === 'string' &&
		(typeof candidate.author === 'string' || candidate.author === null) &&
		typeof candidate.content === 'string' &&
		typeof candidate.timestamp === 'number'
	)
}

export { createMessage, isThreadMessage }
export type { MessageDraft, MessageId, ThreadMessage }
