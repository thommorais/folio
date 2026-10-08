import type { LiveCollectionOptions, LiveSource } from '@thom/pb/realtime'
import type { ANY } from '_/types'

type Live<TEntity extends Record<'id', unknown>, TQuery> = {
	readonly source: LiveSource<ANY, TEntity>
	readonly options: (query: TQuery) => LiveCollectionOptions
}

type Signal<TQuery> = Live<Record<'id', unknown>, TQuery>

export type { Live, Signal }
