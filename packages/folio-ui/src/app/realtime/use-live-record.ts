import { Status as LiveStatus, useLiveCollection } from '@thom/pb/realtime'
import type { Signal } from '@thom/folio-domain/core/ports/live'
import { Status } from '@thom/folio-domain/lib/async-status'
import type { Result } from '@thom/folio-domain/lib/result'
import { useEffect, useEffectEvent, useRef, useState } from 'react'
import { useAsyncState } from './use-async-state'

type Identified = { readonly id: string }

type RecordState<T> =
	| { readonly status: typeof Status.Idle }
	| { readonly status: typeof Status.Loading }
	| { readonly status: typeof Status.Ready; readonly data: T }
	| { readonly status: typeof Status.Gone; readonly title: string }
	| { readonly status: typeof Status.Failed; readonly message: string }

type RecordLive = Signal<string>

type Naming<T> = T extends { readonly title: string }
	? { readonly titleOf?: (record: T) => string }
	: { readonly titleOf: (record: T) => string }

type Options<T extends Identified> = {
	readonly load: () => Promise<Result<T>>
	readonly live: RecordLive
	readonly reload?: (id: string) => Promise<Result<T>>
	readonly deps: readonly unknown[]
	readonly skip?: boolean
} & Naming<T>

const ownTitle = <T,>(record: T): string => (record as { readonly title: string }).title

const useLiveRecord = <T extends Identified>({
	load,
	live,
	reload,
	deps,
	skip = false,
	titleOf = ownTitle,
}: Options<T>): RecordState<T> => {
	const { state, patch } = useAsyncState(load, deps, skip)
	const [gone, setGone] = useState<string | undefined>(undefined)

	// oxlint-disable-next-line react-hooks/exhaustive-deps
	useEffect(() => {
		setGone(undefined)
	}, deps)

	const latest = useRef<T | undefined>(undefined)
	if (state.status === Status.Ready) latest.current = state.data

	const id = state.status === Status.Ready ? state.data.id : undefined

	const changes = useLiveCollection(live.source, { ...(id === undefined ? {} : live.options(id)), perPage: 1, skip: skip || id === undefined }).state

	const apply = useEffectEvent((found: T | undefined) => {
		if (gone !== undefined || id === undefined) return

		if (found === undefined) {
			setGone(latest.current === undefined ? '' : titleOf(latest.current))
			return
		}

		if (reload === undefined) {
			patch(() => found)
			return
		}

		void reload(id).then(result => {
			if (result.success) patch(() => result.value)
		})
	})

	useEffect(() => {
		if (changes.status === LiveStatus.Ready) apply(changes.items[0] as T | undefined)
	}, [changes])

	if (skip) return { status: Status.Idle }

	if (gone !== undefined) return { status: Status.Gone, title: gone }

	return state
}

export { useLiveRecord }
export type { RecordLive, RecordState }
