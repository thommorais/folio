import type { WidgetStateManager } from '../../application/use-cases/widget-state.manager'
import type { AuthorId } from '../../domain/value-objects/author.vo'

type SubmitHandler = {
	submitNewThread: (shadow: ShadowRoot) => void
	submitReply: (shadow: ShadowRoot, threadId: string) => void
	submitNewDoc: (shadow: ShadowRoot) => void
	submitCorrection: (shadow: ShadowRoot, docId: string) => void
}

const fieldValue = (shadow: ShadowRoot, id: string): string =>
	(shadow.getElementById(id) as HTMLInputElement | HTMLTextAreaElement | null)?.value.trim() ?? ''

const clear = (shadow: ShadowRoot, id: string): void => {
	const field = shadow.getElementById(id) as HTMLInputElement | HTMLTextAreaElement | null
	if (field) field.value = ''
}

/**
 * The author is resolved from identity rather than typed in, so `author` is a
 * getter: the session can change (sign in, sign out) while a handler lives.
 */
const createSubmitHandler = (stateManager: WidgetStateManager, author: () => AuthorId | null): SubmitHandler => ({
	submitNewThread: (shadow: ShadowRoot): void => {
		const content = fieldValue(shadow, 'comment-input')
		if (!content) return

		stateManager.startThread(author(), content)
	},

	submitReply: (shadow: ShadowRoot, threadId: string): void => {
		const content = fieldValue(shadow, 'reply-input')
		if (!content) return

		stateManager.replyToThread(threadId, author(), content)
		clear(shadow, 'reply-input')
	},

	submitNewDoc: (shadow: ShadowRoot): void => {
		const content = fieldValue(shadow, 'doc-input')
		if (!content) return

		stateManager.startDoc(author(), content)
	},

	submitCorrection: (shadow: ShadowRoot, docId: string): void => {
		const content = fieldValue(shadow, 'correction-input')
		if (!content) return

		stateManager.submitCorrection(docId, author(), content)
		clear(shadow, 'correction-input')
	},
})

export { createSubmitHandler }
export type { SubmitHandler }
