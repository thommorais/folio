import { Status as LiveStatus, type LiveCollectionState } from '@thom/pb/realtime'
import type { Changed } from '@thom/folio-domain/core/ports/live'
import type { Result } from '@thom/folio-domain/lib/result'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useEffect } from 'react'
import { type AsyncState, useAsyncState } from './use-async-state'

type Options<T> = {
	readonly load: () => Promise<Result<readonly T[]>>
	readonly deps: readonly unknown[]
	readonly signals: readonly LiveCollectionState<Changed>[]
}

const stamp = (signal: LiveCollectionState<Changed>): string => {
	if (signal.status !== LiveStatus.Ready) return signal.status

	const [first] = signal.items

	return `${signal.totalItems}:${String(first?.id)}:${String(first?.updated)}`
}

type SignaledOptions<T> = {
	readonly load: () => Promise<Result<T>>
	readonly deps: readonly unknown[]
	readonly signals: readonly LiveCollectionState<Changed>[]
}

const useSignaledList = <T>(options: Options<T>): AsyncState<readonly T[]> => useSignaled(options)

const useSignaled = <T>({ load, deps, signals }: SignaledOptions<T>): AsyncState<T> => {
	const { state, refetch } = useAsyncState(load, deps, true, true)

	const failed = signals.find(signal => signal.status === LiveStatus.Failed)
	const ready = signals.every(signal => signal.status === LiveStatus.Ready)

	const watched = [ready, ...signals.map(stamp), ...deps]

	useEffect(() => {
		if (ready) void refetch()
		// oxlint-disable-next-line react-hooks/exhaustive-deps
	}, watched)

	if (failed?.status === LiveStatus.Failed) return { status: Status.Failed, message: failed.message }

	return state
}

export { useSignaled, useSignaledList }
