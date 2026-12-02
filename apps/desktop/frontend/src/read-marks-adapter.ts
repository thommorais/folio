import type { ReadMarks } from '@thom/folio-domain/core/domain/needs-you'
import type { ReadMarksPort } from '@thom/folio-domain/core/ports/needs-you'
import { err, ok } from '@thom/folio-domain/lib/result'

type Store = {
	readonly get: (key: string) => Promise<unknown>
	readonly set: (key: string, value: unknown) => Promise<void>
}

const KEY = 'needsYou.read'

const toError = (error: unknown) => (error instanceof Error ? error : new Error(String(error)))

const toMarks = (value: unknown): ReadMarks =>
	typeof value === 'object' && value !== null
		? Object.fromEntries(Object.entries(value).filter((entry): entry is [string, string] => typeof entry[1] === 'string'))
		: {}

const createReadMarksAdapter = (store: Store): ReadMarksPort => ({
	load: async () => {
		try {
			return ok(toMarks(await store.get(KEY)))
		} catch (error) {
			return err(toError(error))
		}
	},
	save: async marks => {
		try {
			await store.set(KEY, marks)
			return ok(undefined)
		} catch (error) {
			return err(toError(error))
		}
	},
})

export { createReadMarksAdapter }
