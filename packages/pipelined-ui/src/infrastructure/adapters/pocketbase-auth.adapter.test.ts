import type PocketBase from 'pocketbase'
import { describe, expect, it, vi } from 'vitest'
import { createPocketBaseAuthAdapter } from './pocketbase-auth.adapter'

const record = {
	id: 'jeesygpqo1w5pp6',
	email: 'thommorais@gmail.com',
	name: 'Thom',
	avatar: '',
}

type Overrides = {
	authWithPassword?: ReturnType<typeof vi.fn>
	authRefresh?: ReturnType<typeof vi.fn>
	isValid?: boolean
	stored?: typeof record | null
}

const fakeClient = (overrides: Overrides = {}) => {
	const collection = {
		authWithPassword: overrides.authWithPassword ?? vi.fn(async () => ({ record })),
		authRefresh: overrides.authRefresh ?? vi.fn(async () => ({ record })),
	}
	const authStore = {
		isValid: overrides.isValid ?? false,
		record: overrides.stored ?? null,
		clear: vi.fn(function (this: { record: unknown; isValid: boolean }) {
			this.record = null
			this.isValid = false
		}),
	}

	const client = { collection: () => collection, authStore }
	return { client: client as unknown as PocketBase, collection, authStore }
}

const rejectWith = (status: number) =>
	vi.fn(async () => {
		throw Object.assign(new Error('failed'), { status })
	})

describe('signIn', () => {
	it('passes the trimmed identity to the SDK and maps the record', async () => {
		const { client, collection } = fakeClient()
		const result = await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).signIn({
			email: '  thommorais@gmail.com  ',
			password: 'pw',
		})

		expect(collection.authWithPassword).toHaveBeenCalledWith('thommorais@gmail.com', 'pw')
		expect(result).toEqual({ ok: true, user: { id: record.id, name: 'Thom' } })
	})

	it('falls back to the email local part when the record has no name', async () => {
		const { client } = fakeClient({
			authWithPassword: vi.fn(async () => ({ record: { ...record, name: '' } })),
		})
		const result = await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).signIn({
			email: record.email,
			password: 'pw',
		})

		expect(result).toEqual({ ok: true, user: { id: record.id, name: 'thommorais' } })
	})

	it('reports a rejected credential', async () => {
		const { client } = fakeClient({ authWithPassword: rejectWith(400) })
		const result = await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).signIn({
			email: record.email,
			password: 'nope',
		})

		expect(result).toEqual({ ok: false, error: 'That email and password did not match.' })
	})

	it('reports an unreachable server distinctly from a rejection', async () => {
		const { client } = fakeClient({ authWithPassword: rejectWith(0) })
		const result = await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).signIn({
			email: record.email,
			password: 'pw',
		})

		expect(result).toEqual({ ok: false, error: 'Could not reach the server. Check your connection.' })
	})
})

describe('restore', () => {
	it('returns null when the store holds no valid session', async () => {
		const { client, collection } = fakeClient({ isValid: false })

		expect(await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).restore()).toBeNull()
		expect(collection.authRefresh).not.toHaveBeenCalled()
	})

	it('refreshes a stored session against the server', async () => {
		const { client, collection } = fakeClient({ isValid: true, stored: record })

		const user = await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).restore()

		expect(collection.authRefresh).toHaveBeenCalled()
		expect(user).toEqual({ id: record.id, name: 'Thom' })
	})

	it('clears a session the server rejects', async () => {
		const { client, authStore } = fakeClient({
			isValid: true,
			stored: record,
			authRefresh: rejectWith(401),
		})

		expect(await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).restore()).toBeNull()
		expect(authStore.clear).toHaveBeenCalled()
	})

	it('keeps the session when the server is unreachable', async () => {
		const { client, authStore } = fakeClient({
			isValid: true,
			stored: record,
			authRefresh: rejectWith(0),
		})

		expect(await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).restore()).toEqual({
			id: record.id,
			name: 'Thom',
		})
		expect(authStore.clear).not.toHaveBeenCalled()
	})
})

describe('signOut', () => {
	it('clears the SDK auth store', async () => {
		const { client, authStore } = fakeClient({ isValid: true, stored: record })
		await createPocketBaseAuthAdapter({ baseUrl: 'http://x', client }).signOut()

		expect(authStore.clear).toHaveBeenCalled()
	})
})
