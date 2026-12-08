import type { Safe } from '@thom/safe-return'
import type { Knowledge } from '../domain/knowledge'

const KnowledgeError = {
	NotFound: 'not-found',
	Unavailable: 'unavailable',
} as const

type KnowledgeError = (typeof KnowledgeError)[keyof typeof KnowledgeError]

type KnowledgePort = {
	readonly list: () => Promise<Safe<readonly Knowledge[], KnowledgeError>>
	readonly get: (reference: string) => Promise<Safe<Knowledge, KnowledgeError>>
}

export { KnowledgeError }
export type { KnowledgePort }
