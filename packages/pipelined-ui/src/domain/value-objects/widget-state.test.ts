import { describe, expect, it } from 'vitest'
import { inboxTabOf, panelViewOf } from './widget-state.vo'

describe('panelViewOf', () => {
	it('treats the thread and doc tabs as the inbox view', () => {
		expect(panelViewOf('thread')).toBe('inbox')
		expect(panelViewOf('doc')).toBe('inbox')
	})

	it('treats preferences as its own view', () => {
		expect(panelViewOf('preferences')).toBe('preferences')
	})
})

describe('inboxTabOf', () => {
	it('keeps the thread and doc tabs as themselves', () => {
		expect(inboxTabOf('thread')).toBe('thread')
		expect(inboxTabOf('doc')).toBe('doc')
	})

	it('falls back to threads when the panel is on preferences, so returning to the inbox lands somewhere valid', () => {
		expect(inboxTabOf('preferences')).toBe('thread')
	})
})
