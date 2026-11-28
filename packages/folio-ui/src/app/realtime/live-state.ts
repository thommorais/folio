import { Status as LiveStatus, type LiveCollectionState } from '@thom/pb/realtime'
import { Status } from '@thom/folio-domain/lib/async-status'
import type { AsyncState } from './use-async-state'

const toAsyncState = <T,>(state: LiveCollectionState<T>): AsyncState<readonly T[]> => {
	if (state.status === LiveStatus.Ready) return { status: Status.Ready, data: state.items }
	if (state.status === LiveStatus.Failed) return { status: Status.Failed, message: state.message }

	return { status: Status.Loading }
}

export { toAsyncState }
