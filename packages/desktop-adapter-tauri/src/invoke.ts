import { err, ok, type Safe } from '@thom/safe-return'

type Invoke = <T>(command: string, args?: Record<string, unknown>) => Promise<T>

const CallFailure = {
	NotOpen: 'not-open',
	NotFound: 'not-found',
	NoWorkspace: 'no-workspace',
	Invalid: 'invalid',
	Conflict: 'conflict',
	Unavailable: 'unavailable',
} as const

type CallFailure = (typeof CallFailure)[keyof typeof CallFailure]

const classify = (reason: unknown): CallFailure => {
	const message = String(reason)
	if (message.includes('open a workspace first')) return CallFailure.NotOpen
	if (message === 'not found: folio.toml') return CallFailure.NoWorkspace
	if (message.startsWith('not found')) return CallFailure.NotFound
	if (message.startsWith('conflict')) return CallFailure.Conflict
	if (/ (is required|must be at most|is invalid)/.test(message)) return CallFailure.Invalid
	return CallFailure.Unavailable
}

const call = async <T>(
	invoke: Invoke,
	command: string,
	args?: Record<string, unknown>,
): Promise<Safe<T, CallFailure>> => {
	try {
		return ok(await invoke<T>(command, args))
	} catch (reason) {
		return err(classify(reason))
	}
}

export { call, CallFailure, classify }
export type { Invoke }
