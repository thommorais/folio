import type { Safe } from '@thom/safe-return'
import type { SearchHit, SearchKind } from '../domain/search'

const SearchError = {
	Unavailable: 'unavailable',
} as const

type SearchError = (typeof SearchError)[keyof typeof SearchError]

type SearchOptions = {
	readonly project?: string
	readonly kind?: SearchKind
}

type SearchPort = {
	readonly query: (text: string, options: SearchOptions) => Promise<Safe<readonly SearchHit[], SearchError>>
}

export { SearchError }
export type { SearchOptions, SearchPort }
