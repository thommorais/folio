// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest'
import { createClickHandler } from './click.handler'

const OWNER = { id: 'owner-1', name: 'Thom' }
const OTHER = { id: 'other-2', name: 'Ada' }

const doc = {
	id: 'doc-1',
	author: OWNER.id,
	anchor: { xpath: '//p', page: 'host/x', offsetRatio: { x: 0.5, y: 0.5 } },
	content: 'a doc',
	corrections: [{ id: 'corr-1', author: OTHER.id, content: 'fix', status: 'pending', timestamp: 1 }],
	createdAt: 1,
}

const stateManager = () => ({
	getState: vi.fn(() => ({ mode: 'idle', lastTool: 'thread', activeDocId: null })),
	getVisibleDocs: vi.fn(() => [doc]),
	deleteDoc: vi.fn(),
	acceptCorrection: vi.fn(),
	dismissCorrection: vi.fn(),
	deleteCorrection: vi.fn(),
})

/** Builds a shadow root holding one button carrying the given data attributes. */
const clickOn = (attributes: Record<string, string>, currentUser: typeof OWNER | null) => {
	const host = document.createElement('div')
	const shadow = host.attachShadow({ mode: 'open' })
	const button = document.createElement('button')
	for (const [name, value] of Object.entries(attributes)) button.setAttribute(name, value)
	shadow.appendChild(button)

	const manager = stateManager()
	const signOut = vi.fn()
	const handler = createClickHandler({
		stateManager: manager as never,
		currentUser: () => currentUser,
		onSignOut: signOut,
	})

	handler({ target: button } as unknown as Event, shadow)
	return { ...manager, signOut }
}

describe('owner-gated actions', () => {
	it('lets the doc author delete their own doc', () => {
		const manager = clickOn({ 'data-delete-doc': 'doc-1' }, OWNER)
		expect(manager.deleteDoc).toHaveBeenCalledWith('doc-1')
	})

	it('refuses a delete from someone who is not the author', () => {
		const manager = clickOn({ 'data-delete-doc': 'doc-1' }, OTHER)
		expect(manager.deleteDoc).not.toHaveBeenCalled()
	})

	it('refuses a delete when nobody is signed in', () => {
		const manager = clickOn({ 'data-delete-doc': 'doc-1' }, null)
		expect(manager.deleteDoc).not.toHaveBeenCalled()
	})

	it('lets the doc author accept a correction', () => {
		const manager = clickOn({ 'data-accept-correction': 'corr-1', 'data-doc-id': 'doc-1' }, OWNER)
		expect(manager.acceptCorrection).toHaveBeenCalledWith('doc-1', 'corr-1')
	})

	it('refuses an accept from a non-author', () => {
		const manager = clickOn({ 'data-accept-correction': 'corr-1', 'data-doc-id': 'doc-1' }, OTHER)
		expect(manager.acceptCorrection).not.toHaveBeenCalled()
	})

	it('lets the doc author dismiss a correction', () => {
		const manager = clickOn({ 'data-dismiss-correction': 'corr-1', 'data-doc-id': 'doc-1' }, OWNER)
		expect(manager.dismissCorrection).toHaveBeenCalledWith('doc-1', 'corr-1')
	})

	it('lets the correction author delete their own correction', () => {
		const manager = clickOn({ 'data-delete-correction': 'corr-1', 'data-doc-id': 'doc-1' }, OTHER)
		expect(manager.deleteCorrection).toHaveBeenCalledWith('doc-1', 'corr-1')
	})

	it('refuses a correction delete from someone else', () => {
		const manager = clickOn({ 'data-delete-correction': 'corr-1', 'data-doc-id': 'doc-1' }, OWNER)
		expect(manager.deleteCorrection).not.toHaveBeenCalled()
	})
})

describe('sign out', () => {
	it('clears the session when the panel footer button is clicked', () => {
		const manager = clickOn({ id: 'sign-out-btn' }, OWNER)
		expect(manager.signOut).toHaveBeenCalled()
	})

	it('ignores unrelated clicks', () => {
		const manager = clickOn({ id: 'something-else' }, OWNER)
		expect(manager.signOut).not.toHaveBeenCalled()
	})
})
