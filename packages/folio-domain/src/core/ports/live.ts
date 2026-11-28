import type { LiveCollectionOptions, LiveSource } from '@thom/pb/realtime'
import type { ANY } from '@thom/folio-domain/types'

type Live<TEntity extends Record<'id', unknown>, TQuery> = {
	readonly source: LiveSource<ANY, TEntity>
	readonly options: (query: TQuery) => LiveCollectionOptions
}

type Signal<TQuery> = Live<Record<'id', unknown>, TQuery>

type Changed = { readonly id: unknown; readonly updated: unknown }

type ChangeSignal<TQuery> = Live<Changed, TQuery>

export type { ChangeSignal, Changed, Live, Signal }
