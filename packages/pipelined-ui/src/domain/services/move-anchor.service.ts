import type { DocId } from '../entities/doc.entity'
import type { ThreadId } from '../entities/thread.entity'
import type { PinAnchor } from '../value-objects/pin-anchor.vo'
import type { WidgetState } from '../value-objects/widget-state.vo'

export const moveThreadAnchor = (state: WidgetState, threadId: ThreadId, anchor: PinAnchor): WidgetState => ({
	...state,
	threads: state.threads.map(thread => (thread.id === threadId ? { ...thread, anchor } : thread)),
})

export const moveDocAnchor = (state: WidgetState, docId: DocId, anchor: PinAnchor): WidgetState => ({
	...state,
	docs: state.docs.map(doc => (doc.id === docId ? { ...doc, anchor } : doc)),
})
