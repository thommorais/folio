import { err, ok } from '@thom/safe-return'
import type { InboxReadPort } from '@thom/desktop-core/ports/inbox'

const READ_KEY = 'folio.inbox.read'

const readIds = (): ReadonlySet<string> => {
	try {
		const stored = JSON.parse(window.localStorage.getItem(READ_KEY) ?? '[]') as unknown
		return new Set(Array.isArray(stored) ? stored.filter((id): id is string => typeof id === 'string') : [])
	} catch {
		return new Set()
	}
}

const markRead: InboxReadPort['markRead'] = ids => {
	try {
		const next = new Set([...readIds(), ...ids])
		window.localStorage.setItem(READ_KEY, JSON.stringify([...next]))
		return ok(undefined)
	} catch {
		return err('unavailable')
	}
}

const inboxReadStorage: InboxReadPort = { readIds, markRead }

export { inboxReadStorage }
