import type { CorrectionDraft, CorrectionId } from '../entities/correction.entity'
import type { Doc, DocDraft, DocId } from '../entities/doc.entity'
import { appendCorrection, createDoc, isOnPage, removeCorrection, setCorrectionStatusOn } from '../entities/doc.entity'
import type { WidgetState } from '../value-objects/widget-state.vo'

export type DocService = {
	startDoc: (state: WidgetState, draft: DocDraft) => WidgetState
	submitCorrection: (state: WidgetState, docId: DocId, draft: CorrectionDraft) => WidgetState
	acceptCorrection: (state: WidgetState, docId: DocId, correctionId: CorrectionId) => WidgetState
	dismissCorrection: (state: WidgetState, docId: DocId, correctionId: CorrectionId) => WidgetState
	deleteCorrection: (state: WidgetState, docId: DocId, correctionId: CorrectionId) => WidgetState
	deleteDoc: (state: WidgetState, docId: DocId) => WidgetState
	openDoc: (state: WidgetState, docId: DocId | null) => WidgetState
	getDocsForPage: (state: WidgetState, page: string) => ReadonlyArray<Doc>
	getVisibleDocs: (state: WidgetState, page: string) => ReadonlyArray<Doc>
	findDoc: (state: WidgetState, docId: DocId | null) => Doc | null
}

const mapDoc = (state: WidgetState, docId: DocId, transform: (doc: Doc) => Doc): ReadonlyArray<Doc> =>
	state.docs.map(doc => (doc.id === docId ? transform(doc) : doc))

export const createDocService = (): DocService => ({
	startDoc: (state, draft) => ({
		...state,
		docs: [...state.docs, createDoc(draft)],
		mode: 'idle',
		pendingAnchor: null,
		activeDocId: draft.id,
	}),

	submitCorrection: (state, docId, draft) => ({
		...state,
		docs: mapDoc(state, docId, doc => appendCorrection(doc, draft)),
	}),

	acceptCorrection: (state, docId, correctionId) => ({
		...state,
		docs: mapDoc(state, docId, doc => setCorrectionStatusOn(doc, correctionId, 'accepted')),
	}),

	dismissCorrection: (state, docId, correctionId) => ({
		...state,
		docs: mapDoc(state, docId, doc => setCorrectionStatusOn(doc, correctionId, 'dismissed')),
	}),

	deleteCorrection: (state, docId, correctionId) => ({
		...state,
		docs: mapDoc(state, docId, doc => removeCorrection(doc, correctionId)),
	}),

	deleteDoc: (state, docId) => ({
		...state,
		docs: state.docs.filter(doc => doc.id !== docId),
		activeDocId: state.activeDocId === docId ? null : state.activeDocId,
	}),

	openDoc: (state, docId) => ({
		...state,
		activeDocId: docId,
		activeThreadId: null,
		mode: 'idle',
		pendingAnchor: null,
	}),

	getDocsForPage: (state, page) => state.docs.filter(doc => isOnPage(doc, page)),

	getVisibleDocs: (state, page) => state.docs.filter(doc => isOnPage(doc, page)),

	findDoc: (state, docId) => state.docs.find(doc => doc.id === docId) ?? null,
})
