export const NETWORK_CHANNEL = 'pipelined:network'

export type BackendRequest = {
	url: string
	method: string
	headers: Record<string, string>
	body: string | null
}

export type BackendResponse =
	| { ok: true; status: number; body: string; headers: Record<string, string> }
	| { ok: false; error: string }

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

const routes: readonly [RegExp, readonly string[]][] = [
	[/^\/api\/collections\/users\/(auth-with-password|auth-refresh)$/, ['POST']],
	[/^\/api\/folio\/feedback(\/members)?$/, ['GET']],
	[/^\/api\/folio\/feedback\/(threads|docs)$/, ['POST']],
	[/^\/api\/folio\/feedback\/(threads|docs)\/[a-zA-Z0-9_-]+$/, ['PATCH', 'DELETE']],
	[/^\/api\/folio\/feedback\/threads\/[a-zA-Z0-9_-]+\/messages$/, ['POST']],
	[/^\/api\/folio\/feedback\/threads\/[a-zA-Z0-9_-]+\/messages\/[a-zA-Z0-9_-]+$/, ['DELETE']],
	[/^\/api\/folio\/feedback\/docs\/[a-zA-Z0-9_-]+\/corrections$/, ['POST']],
	[/^\/api\/folio\/feedback\/docs\/[a-zA-Z0-9_-]+\/corrections\/[a-zA-Z0-9_-]+$/, ['PATCH', 'DELETE']],
]

export const isBackendRequest = (value: unknown): value is BackendRequest =>
	isRecord(value) &&
	typeof value.url === 'string' &&
	typeof value.method === 'string' &&
	isRecord(value.headers) &&
	Object.values(value.headers).every(header => typeof header === 'string') &&
	(value.body === null || typeof value.body === 'string')

export const createBackendRequestHandler = (baseUrl: string, fetchRequest: typeof fetch = fetch) => {
	const backend = new URL(baseUrl)
	const prefix = backend.pathname.replace(/\/$/, '')

	return async (value: unknown): Promise<BackendResponse> => {
		if (!isBackendRequest(value)) return { ok: false, error: 'Invalid backend request.' }

		try {
			const url = new URL(value.url)
			const path = url.pathname.slice(prefix.length)
			const methodAllowed = routes.some(([pattern, methods]) => pattern.test(path) && methods.includes(value.method))
			if (
				url.origin !== backend.origin ||
				!url.pathname.startsWith(`${prefix}/`) ||
				url.username ||
				url.password ||
				!methodAllowed
			)
				return { ok: false, error: 'Backend request is not allowed.' }

			const headers = new Headers()
			for (const [key, header] of Object.entries(value.headers)) {
				if (['authorization', 'content-type', 'accept'].includes(key.toLowerCase())) headers.set(key, header)
			}
			const response = await fetchRequest(url.href, {
				method: value.method,
				headers,
				body: value.body,
				credentials: 'omit',
				redirect: 'error',
				signal: AbortSignal.timeout(20_000),
			})
			return {
				ok: true,
				status: response.status,
				body: await response.text(),
				headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
			}
		} catch {
			return { ok: false, error: 'Could not reach the Pipelined server.' }
		}
	}
}
