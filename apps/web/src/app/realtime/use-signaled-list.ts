import { Status as LiveStatus, type LiveCollectionState } from '@thom/pb/realtime'
import type { Result } from '_/lib/result'
import { Status } from '_/lib/async-status'
import { useEffect } from 'react'
import { type AsyncState, useAsyncState } from './use-async-state'

type Options<T> = {
	readonly load: () => Promise<Result<readonly T[]>>
	readonly deps: readonly unknown[]
	readonly signals: readonly LiveCollectionState<unknown>[]
}

type Stamped = { readonly id?: unknown; readonly updated?: unknown }

const stamp = (signal: LiveCollectionState<unknown>): string => {
	if (signal.status !== LiveStatus.Ready) return signal.status

	const [first] = signal.items as readonly (Stamped | undefined)[]

	return `${signal.totalItems}:${String(first?.id)}:${String(first?.updated)}`
}

const useSignaledList = <T,>({ load, deps, signals }: Options<T>): AsyncState<readonly T[]> => {
	const { state, refetch } = useAsyncState(load, deps, true)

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

export { useSignaledList }
