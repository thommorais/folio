import assert from 'node:assert/strict'
import { test } from 'node:test'
import PocketBase from 'pocketbase'
import { type BackendRequest, createBackendRequestHandler, NETWORK_CHANNEL } from '../src/shared/backend-request.ts'
import { extensionFetch } from '../src/shared/extension-fetch.ts'

test('PocketBase login uses the background transport even when page fetch is blocked', async t => {
	const origin = 'https://github.com'
	const previousWindow = Object.getOwnPropertyDescriptor(globalThis, 'window')
	const previousLocation = Object.getOwnPropertyDescriptor(globalThis, 'location')
	const sent: BackendRequest[] = []
	const backend = createBackendRequestHandler('https://folio.journ.app', async (_url, options) => {
		assert.deepEqual(JSON.parse(String(options?.body)), { identity: 'person@example.com', password: 'test-password' })
		return Response.json({ token: 'session-token', record: { id: 'user-id', email: 'person@example.com' } })
	})
	class Page extends EventTarget {
		postMessage(message: { channel: string; id: string; request: BackendRequest }, targetOrigin: string) {
			assert.equal(targetOrigin, origin)
			assert.equal(message.channel, NETWORK_CHANNEL)
			sent.push(message.request)
			void backend(message.request).then(response => {
				this.dispatchEvent(
					Object.assign(new Event('message'), {
						source: this,
						origin,
						data: { channel: NETWORK_CHANNEL, direction: 'response', id: message.id, response },
					}),
				)
			})
		}
	}
	Object.defineProperty(globalThis, 'window', { configurable: true, value: new Page() })
	Object.defineProperty(globalThis, 'location', { configurable: true, value: { origin } })
	t.after(() => {
		if (previousWindow) Object.defineProperty(globalThis, 'window', previousWindow)
		else Reflect.deleteProperty(globalThis, 'window')
		if (previousLocation) Object.defineProperty(globalThis, 'location', previousLocation)
		else Reflect.deleteProperty(globalThis, 'location')
	})
	const pageFetch = t.mock.method(globalThis, 'fetch', async () => {
		throw new Error('Blocked by page CSP')
	})
	const client = new PocketBase('https://folio.journ.app')
	client.beforeSend = (url, options) => ({ url, options: { ...options, fetch: extensionFetch } })
	const result = await client.collection('users').authWithPassword('person@example.com', 'test-password')
	assert.equal(result.record.id, 'user-id')
	assert.equal(client.authStore.token, 'session-token')
	assert.equal(sent.length, 1)
	assert.equal(sent[0]?.url, 'https://folio.journ.app/api/collections/users/auth-with-password')
	assert.equal(pageFetch.mock.calls.length, 0)
})
