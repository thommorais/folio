import { create } from '@journ/reckoner/store'
import { type Art, artOf, type Complexity, IDLE_ART } from '@thom/folio-domain/core/domain/complexity'
import type { IssueId } from '@thom/folio-domain/core/domain/issue'

/** Feeds the chaotic circles canvas directly, so ticket changes redraw it without rendering React. */
const ticketArt = create<Art>({ ...IDLE_ART })

let shown: IssueId | undefined

const showTicketArt = (ticket: IssueId, complexity: Complexity): void => {
	shown = ticket
	ticketArt.assign(artOf(complexity))
}

const clearTicketArt = (ticket: IssueId): void => {
	if (shown !== ticket) return
	shown = undefined
	ticketArt.assign(IDLE_ART)
}

const useTicketArt = (): Art => {
	const { circles, noise } = ticketArt()
	return { circles, noise }
}

export { clearTicketArt, showTicketArt, ticketArt, useTicketArt }
