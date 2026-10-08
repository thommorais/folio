import type { LiveCollectionOptions, LiveSource } from '@thom/pb/realtime'
import type { ANY } from '_/types'

type Live<TEntity extends Record<'id', unknown>, TFilter> = {
	readonly source: LiveSource<ANY, TEntity>
	readonly options: (filter: TFilter) => LiveCollectionOptions
}

export type { Live }
