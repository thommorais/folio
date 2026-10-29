import type PocketBase from 'pocketbase'
import { describe, expect, it, vi } from 'vitest'
import { createPocketBaseDirectoryAdapter } from './pocketbase-directory.adapter'

const client = (send: ReturnType<typeof vi.fn>) => ({ send }) as unknown as PocketBase

describe('createPocketBaseDirectoryAdapter', () => {
	it('asks the endpoint for the page host', async () => {
		const send = vi.fn(async () => ({ members: [] }))
		await createPocketBaseDirectoryAdapter({ client: client(send) }).load('stg.welligence.com/login')

		expect(send).toHaveBeenCalledWith('/api/teams/members', {
			method: 'GET',
			query: { host: 'stg.welligence.com' },
		})
	})

	it('asks another endpoint when given a path', async () => {
		const send = vi.fn(async () => ({ members: [] }))
		await createPocketBaseDirectoryAdapter({ client: client(send), path: '/api/folio/feedback/members' }).load(
			'rumpus.journ.app/settings',
		)

		expect(send).toHaveBeenCalledWith('/api/folio/feedback/members', {
			method: 'GET',
			query: { host: 'rumpus.journ.app' },
		})
	})

	it('returns the members it was given', async () => {
		const send = vi.fn(async () => ({
			members: [
				{ id: 'u1', name: 'Thom' },
				{ id: 'u2', name: 'Ada' },
			],
		}))

		const entries = await createPocketBaseDirectoryAdapter({ client: client(send) }).load('host/x')

		expect(entries).toEqual([
			{ id: 'u1', name: 'Thom' },
			{ id: 'u2', name: 'Ada' },
		])
	})

	// A non-member gets a 403 and an unregistered host a 404. Neither is worth
	// breaking the widget over: names simply stay unresolved.
	it('returns nothing when the directory is refused', async () => {
		const send = vi.fn(async () => {
			throw Object.assign(new Error('forbidden'), { status: 403 })
		})

		await expect(createPocketBaseDirectoryAdapter({ client: client(send) }).load('host/x')).resolves.toEqual([])
	})

	it('tolerates a malformed payload', async () => {
		const send = vi.fn(async () => ({ members: 'nope' }))

		await expect(createPocketBaseDirectoryAdapter({ client: client(send) }).load('host/x')).resolves.toEqual([])
	})
})
