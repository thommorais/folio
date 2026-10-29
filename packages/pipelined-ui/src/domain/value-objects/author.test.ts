import { describe, expect, it } from 'vitest'
import { authorName, isSelf, resolveAuthorId, UNKNOWN_AUTHOR } from './author.vo'

const self = { id: 'u1', name: 'Thom' }
const directory = new Map([
	['u1', 'Thom'],
	['u2', 'Ada'],
])

describe('isSelf', () => {
	it('matches the signed-in user', () => {
		expect(isSelf('u1', self)).toBe(true)
	})

	it('rejects a different user', () => {
		expect(isSelf('u2', self)).toBe(false)
	})

	it('rejects when nobody is signed in', () => {
		expect(isSelf('u1', null)).toBe(false)
	})

	// A deleted author leaves a null relation. If null matched the current user,
	// anyone could delete an orphaned record.
	it('never matches an unknown author', () => {
		expect(isSelf(null, self)).toBe(false)
		expect(isSelf(null, null)).toBe(false)
	})
})

describe('authorName', () => {
	it('names the signed-in user from the session, before any directory arrives', () => {
		expect(authorName('u1', new Map(), self)).toBe('Thom')
	})

	it('resolves another user from the directory', () => {
		expect(authorName('u2', directory, self)).toBe('Ada')
	})

	it('falls back to Unknown for an id nobody knows', () => {
		expect(authorName('ghost', directory, self)).toBe(UNKNOWN_AUTHOR)
	})

	it('falls back to Unknown for a deleted author', () => {
		expect(authorName(null, directory, self)).toBe(UNKNOWN_AUTHOR)
	})
})

describe('resolveAuthorId', () => {
	// The id must come from the widget's own session: a host-supplied user id
	// belongs to the host app and would not resolve against the backend.
	it('takes the id from the session, not the host user', () => {
		expect(resolveAuthorId({ user: { id: 'host-id', name: 'Host' }, session: self })).toBe('u1')
	})

	it('is null when no session exists', () => {
		expect(resolveAuthorId({ user: { id: 'host-id', name: 'Host' }, session: null })).toBeNull()
	})
})
