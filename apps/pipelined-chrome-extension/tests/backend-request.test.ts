import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createBackendRequestHandler } from '../src/shared/backend-request.ts'

const baseUrl = 'https://folio.journ.app'
const request = (path: string, method = 'GET') => ({ url: `${baseUrl}${path}`, method, headers: {}, body: null })

test('forwards login to the configured backend and preserves rejected credentials', async () => {
	let calls = 0
	const handle = createBackendRequestHandler(baseUrl, async (url, options) => {
		calls++
		assert.equal(String(url), `${baseUrl}/api/collections/users/auth-with-password`)
		assert.equal(options?.method, 'POST')
		assert.equal(options?.redirect, 'error')
		assert.equal(options?.credentials, 'omit')
		return new Response('{"message":"Failed to authenticate."}', { status: 400 })
	})
	const result = await handle(request('/api/collections/users/auth-with-password', 'POST'))
	assert.equal(calls, 1)
	assert.ok(result.ok)
	assert.equal(result.status, 400)
})

test('rejects other hosts, administrative endpoints, unsupported methods, and malformed messages', async () => {
	let calls = 0
	const handle = createBackendRequestHandler(baseUrl, async () => {
		calls++
		return new Response('{}')
	})
	for (const value of [
		{ ...request('/api/folio/feedback'), url: 'https://attacker.example/api/folio/feedback' },
		request('/api/collections/_superusers/auth-with-password', 'POST'),
		request('/api/collections/users/records'),
		request('/api/settings'),
		request('/api/folio/feedback', 'TRACE'),
		null,
		{ url: 123 },
	]) {
		assert.equal((await handle(value)).ok, false)
	}
	assert.equal(calls, 0)
})

test('supports widget data and directory requests without forwarding arbitrary headers', async () => {
	const handle = createBackendRequestHandler(baseUrl, async (_url, options) => {
		const headers = new Headers(options?.headers)
		assert.equal(headers.get('Authorization'), 'token')
		assert.equal(headers.has('Cookie'), false)
		return new Response(null, { status: 204 })
	})
	for (const path of ['/api/folio/feedback/members?host=github.com', '/api/folio/feedback?host=github.com&page=%2F']) {
		const result = await handle({ ...request(path), headers: { Authorization: 'token', Cookie: 'secret' } })
		assert.ok(result.ok)
		assert.equal(result.status, 204)
	}
})

test('returns a connection error when the backend cannot be reached', async () => {
	const handle = createBackendRequestHandler(baseUrl, async () => {
		throw new Error('connection refused')
	})
	const result = await handle(request('/api/folio/feedback'))
	assert.deepEqual(result, { ok: false, error: 'Could not reach the Pipelined server.' })
})

const feedbackRoutes: [string, string[]][] = [
	['/api/folio/feedback', ['GET']],
	['/api/folio/feedback/members', ['GET']],
	['/api/folio/feedback/threads', ['POST']],
	['/api/folio/feedback/threads/thread-1', ['PATCH', 'DELETE']],
	['/api/folio/feedback/threads/thread-1/messages', ['POST']],
	['/api/folio/feedback/threads/thread-1/messages/message-1', ['DELETE']],
	['/api/folio/feedback/docs', ['POST']],
	['/api/folio/feedback/docs/doc-1', ['PATCH', 'DELETE']],
	['/api/folio/feedback/docs/doc-1/corrections', ['POST']],
	['/api/folio/feedback/docs/doc-1/corrections/correction-1', ['PATCH', 'DELETE']],
]

test('forwards every Folio feedback operation with its body and query', async () => {
	const sent: { url: string; method: string; body: unknown }[] = []
	const handle = createBackendRequestHandler(baseUrl, async (url, options) => {
		sent.push({ url: String(url), method: options?.method ?? '', body: options?.body })
		return Response.json({})
	})
	for (const [path, methods] of feedbackRoutes) {
		for (const method of methods) {
			const url = `${path}?host=example.com&page=%2Fsettings`
			const body = method === 'GET' ? null : '{"content":"Feedback"}'
			assert.equal((await handle({ ...request(url, method), body })).ok, true, `${method} ${path}`)
			assert.deepEqual(sent.at(-1), { url: `${baseUrl}${url}`, method, body })
		}
	}
})

test('rejects unsupported methods and endpoints without contacting Folio', async () => {
	let calls = 0
	const handle = createBackendRequestHandler(baseUrl, async () => {
		calls++
		return Response.json({})
	})
	for (const [path, methods] of feedbackRoutes) {
		for (const method of ['GET', 'POST', 'PATCH', 'DELETE', 'PUT', 'TRACE']) {
			if (!methods.includes(method)) assert.equal((await handle(request(path, method))).ok, false, `${method} ${path}`)
		}
	}
	for (const path of [
		'/api/collections/threads/records',
		'/api/collections/journ_feedback_threads/records',
		'/api/teams/members',
		'/api/folio/feedback/threads/thread-1/dismiss',
		'/api/folio/feedback/threads/thread-1/ticket',
		'/api/folio/feedback/docs/doc-1/messages',
		'/api/folio/feedback/threads/thread-1/corrections',
	]) {
		assert.equal((await handle(request(path))).ok, false, path)
	}
	assert.equal(calls, 0)
})
