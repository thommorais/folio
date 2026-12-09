import { SearchError, type SearchPort } from '@thom/desktop-core/ports/search'
import { err, ok } from '@thom/safe-return'
import { type SearchHitDto, toSearchHit } from './dto'
import { call, type Invoke } from './invoke'

const createTauriSearch = (invoke: Invoke): SearchPort => ({
	query: async (text, { project, kind }) => {
		const result = await call<SearchHitDto[]>(invoke, 'search', {
			text,
			project: project ?? null,
			kind: kind ?? null,
		})
		return result.success ? ok(result.data.map(toSearchHit)) : err(SearchError.Unavailable)
	},
})

export { createTauriSearch }
