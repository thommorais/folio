import { type BackendResponse, NETWORK_CHANNEL } from './backend-request.ts'

// The page's CSP applies to the main-world widget, so its network calls are
// relayed through the isolated script to the extension's service worker.
export const extensionFetch: typeof fetch = async (input, options) => {
	const request = new Request(input, options)
	const body = request.method === 'GET' || request.method === 'HEAD' ? null : await request.text()
	const id = crypto.randomUUID()

	const result = await new Promise<BackendResponse>((resolve, reject) => {
		const cleanup = () => {
			clearTimeout(timer)
			window.removeEventListener('message', receive)
			request.signal.removeEventListener('abort', abort)
		}
		const abort = () => {
			cleanup()
			reject(request.signal.reason)
		}
		const receive = (event: MessageEvent) => {
			if (event.source !== window || event.origin !== location.origin) return
			if (event.data?.channel !== NETWORK_CHANNEL || event.data?.direction !== 'response' || event.data?.id !== id)
				return
			cleanup()
			resolve(event.data.response as BackendResponse)
		}
		const timer = setTimeout(() => {
			cleanup()
			reject(new Error('The extension did not respond to the backend request. Reload the page.'))
		}, 30_000)
		window.addEventListener('message', receive)
		request.signal.addEventListener('abort', abort, { once: true })
		if (request.signal.aborted) {
			abort()
			return
		}
		window.postMessage(
			{
				channel: NETWORK_CHANNEL,
				direction: 'request',
				id,
				request: { url: request.url, method: request.method, headers: Object.fromEntries(request.headers), body },
			},
			location.origin,
		)
	})

	if (!result.ok) throw new Error(result.error)
	return new Response([204, 205, 304].includes(result.status) ? null : result.body, {
		status: result.status,
		headers: result.headers,
	})
}
