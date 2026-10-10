import { create } from '@thom/pb/store'
import { type Art, artOf, type Complexity } from '_/core/domain/complexity'
import type { IssueId } from '_/core/domain/issue'

type TicketArtState = Complexity & {
	readonly ticket: IssueId | undefined
}

const IDLE: TicketArtState = { ticket: undefined, complexity: 0, childComplexity: 0, childCount: 0 }

const store = create<TicketArtState>(IDLE)

const showTicketArt = (ticket: IssueId, complexity: Complexity): void => store.assign({ ticket, ...complexity })

const clearTicketArt = (ticket: IssueId): void => {
	if (store.getState().ticket === ticket) store.assign(IDLE)
}

const useTicketArt = (): Art => {
	const { ticket, complexity, childComplexity, childCount } = store()
	return artOf(ticket === undefined ? undefined : { complexity, childComplexity, childCount })
}

export { clearTicketArt, showTicketArt, useTicketArt }
