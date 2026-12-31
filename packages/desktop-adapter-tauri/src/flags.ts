import type { Flag } from '@thom/desktop-core/domain/flag'
import type { FlagsPort } from '@thom/desktop-core/ports/flags'
import { err, ok } from '@thom/safe-return'
import { call, type Invoke } from './invoke'

type FlagDto = Omit<Flag, 'at'> & { readonly at: string }

const createTauriFlags = (invoke: Invoke): FlagsPort => ({
	list: async project => {
		const result = await call<FlagDto[]>(invoke, 'list_flags', { project })
		return result.success
			? ok(result.data.map(flag => ({ ...flag, at: new Date(flag.at) })))
			: err('unavailable' as const)
	},
})

export { createTauriFlags }
