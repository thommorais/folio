// @vitest-environment jsdom
import { render } from 'lit'
import { describe, expect, it } from 'vitest'
import type { Thread } from '../../../domain/entities/thread.entity'
import { createThreadRenderer } from './thread.renderer'

const STARTER = { id: 'starter', name: 'Starter' }
const REPLIER = { id: 'replier', name: 'Replier' }
const BYSTANDER = { id: 'bystander', name: 'Bystander' }

const thread: Thread = {
	id: 'thread-1',
	anchor: { xpath: '//p', page: 'host/x', offsetRatio: { x: 0.5, y: 0.5 } },
	messages: [
		{ id: 'm1', author: STARTER.id, content: 'opening', timestamp: 1 },
		{ id: 'm2', author: REPLIER.id, content: 'a reply', timestamp: 2 },
	],
	resolved: false,
	createdAt: 1,
}

const namer = (id: string | null) => (id === null ? 'Unknown' : id)

const deletableFor = (user: { id: string; name: string } | null): string[] => {
	const host = document.createElement('div')
	const renderer = createThreadRenderer(namer, user)
	render(renderer.renderThread(thread, { x: 10, y: 10, exact: true }), host)

	return [...host.querySelectorAll('[data-remove-message]')].map(node => node.getAttribute('data-remove-message') ?? '')
}

describe('message delete visibility', () => {
	it('offers delete only on your own messages', () => {
		expect(deletableFor(STARTER)).toEqual(['m1'])
		expect(deletableFor(REPLIER)).toEqual(['m2'])
	})

	it('offers nothing to a bystander', () => {
		expect(deletableFor(BYSTANDER)).toEqual([])
	})

	it('offers nothing when nobody is signed in', () => {
		expect(deletableFor(null)).toEqual([])
	})
})
