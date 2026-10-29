import type { AuthorId } from '../value-objects/author.vo'
import type { PinAnchor } from '../value-objects/pin-anchor.vo'
import type { MessageDraft, ThreadMessage } from './message.entity'
import { createMessage, isThreadMessage } from './message.entity'

type ThreadId = string

type Thread = {
	readonly id: ThreadId
	readonly anchor: PinAnchor
	readonly messages: ReadonlyArray<ThreadMessage>
	readonly resolved: boolean
	readonly createdAt: number
}

type ThreadDraft = {
	readonly id: ThreadId
	readonly anchor: PinAnchor
	readonly message: MessageDraft
}

const createThread = ({ id, anchor, message }: ThreadDraft): Thread => ({
	id,
	anchor,
	messages: [createMessage(message)],
	resolved: false,
	createdAt: message.timestamp,
})

const appendMessage = (thread: Thread, draft: MessageDraft): Thread => ({
	...thread,
	messages: [...thread.messages, createMessage(draft)],
})

const removeMessage = (thread: Thread, messageId: string): Thread => ({
	...thread,
	messages: thread.messages.filter(message => message.id !== messageId),
})

const setResolved = (thread: Thread, resolved: boolean): Thread => ({
	...thread,
	resolved,
})

const isOnPage = (thread: Thread, page: string): boolean => thread.anchor.page === page

const messageCount = (thread: Thread): number => thread.messages.length

const firstAuthorId = (thread: Thread): AuthorId | null => thread.messages[0]?.author ?? null

const isEmpty = (thread: Thread): boolean => thread.messages.length === 0

const isThread = (value: unknown): value is Thread => {
	if (typeof value !== 'object' || value === null) return false

	const candidate = value as Record<string, unknown>
	const anchor = candidate.anchor as Record<string, unknown> | null | undefined
	const ratio = anchor?.offsetRatio as Record<string, unknown> | undefined

	return (
		typeof candidate.id === 'string' &&
		typeof candidate.createdAt === 'number' &&
		typeof candidate.resolved === 'boolean' &&
		Array.isArray(candidate.messages) &&
		candidate.messages.length > 0 &&
		candidate.messages.every(isThreadMessage) &&
		typeof anchor === 'object' &&
		anchor !== null &&
		typeof anchor.xpath === 'string' &&
		typeof anchor.page === 'string' &&
		typeof ratio?.x === 'number' &&
		typeof ratio?.y === 'number'
	)
}

export {
	appendMessage,
	createThread,
	firstAuthorId,
	isEmpty,
	isOnPage,
	isThread,
	messageCount,
	removeMessage,
	setResolved,
}
export type { Thread, ThreadDraft, ThreadId }
