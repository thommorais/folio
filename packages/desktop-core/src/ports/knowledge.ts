import type { Safe } from '@thom/safe-return'
import type { Knowledge } from '../domain/knowledge'

const KnowledgeError = {
	NotFound: 'not-found',
	Invalid: 'invalid',
	Unavailable: 'unavailable',
} as const

type KnowledgeError = (typeof KnowledgeError)[keyof typeof KnowledgeError]

type KnowledgeDraft = {
	readonly title: string
	readonly body: string
	readonly tags: readonly string[]
}

type KnowledgePort = {
	readonly list: () => Promise<Safe<readonly Knowledge[], KnowledgeError>>
	readonly get: (reference: string) => Promise<Safe<Knowledge, KnowledgeError>>
	readonly create: (draft: KnowledgeDraft) => Promise<Safe<Knowledge, KnowledgeError>>
	readonly update: (reference: string, draft: KnowledgeDraft) => Promise<Safe<Knowledge, KnowledgeError>>
}

export { KnowledgeError }
export type { KnowledgeDraft, KnowledgePort }
