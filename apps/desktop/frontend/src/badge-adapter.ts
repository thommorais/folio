import type { BadgePort } from '@thom/folio-domain/core/ports/needs-you'
import { err, ok } from '@thom/folio-domain/lib/result'

type Dock = {
	readonly set: (label: string) => Promise<void>
	readonly remove: () => Promise<void>
}

const createBadgeAdapter = (dock: Dock): BadgePort => ({
	show: async count => {
		try {
			await (count > 0 ? dock.set(String(count)) : dock.remove())
			return ok(undefined)
		} catch (error) {
			return err(error instanceof Error ? error : new Error(String(error)))
		}
	},
})

export { createBadgeAdapter }
