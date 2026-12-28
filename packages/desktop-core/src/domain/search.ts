const SEARCH_KINDS = [
	'ticket',
	'plan',
	'decision',
	'interview',
	'feedback',
	'journal',
	'doc',
	'log',
	'handoff',
	'resolution',
	'knowledge',
] as const

type SearchKind = (typeof SEARCH_KINDS)[number]

type SearchHit = {
	readonly kind: SearchKind
	readonly id: string
	readonly projectSlug?: string
	readonly slug?: string
	readonly title: string
	readonly snippet: string
	readonly archived?: boolean
}

const SEARCH_KIND_ORDER: readonly SearchKind[] = [
	'ticket',
	'plan',
	'doc',
	'journal',
	'decision',
	'knowledge',
	'log',
	'handoff',
	'resolution',
	'interview',
	'feedback',
]

const groupHits = (
	hits: readonly SearchHit[],
): readonly { readonly kind: SearchKind; readonly hits: readonly SearchHit[] }[] =>
	SEARCH_KIND_ORDER.flatMap(kind => {
		const grouped = hits.filter(hit => hit.kind === kind)
		return grouped.length > 0 ? [{ kind, hits: grouped }] : []
	})

export { groupHits, SEARCH_KINDS, SEARCH_KIND_ORDER }
export type { SearchHit, SearchKind }
