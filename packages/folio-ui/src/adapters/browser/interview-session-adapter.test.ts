import { beforeEach, describe, expect, it } from 'vitest'
import { createInterviewSessionAdapter } from './interview-session-adapter'

describe('interview session adapter', () => {
	beforeEach(() => localStorage.clear())

	it('reads a blank session when nothing was stored', () => {
		expect(createInterviewSessionAdapter().read('i1')).toEqual({ staged: {}, drafts: {} })
	})

	it('reads back what was written, per interview', () => {
		const adapter = createInterviewSessionAdapter()
		adapter.write('i1', { staged: { q1: { kind: 'accept' } }, drafts: { q1: { text: 'half a thought' } } })

		expect(adapter.read('i1')).toEqual({
			staged: { q1: { kind: 'accept' } },
			drafts: { q1: { text: 'half a thought' } },
		})
		expect(adapter.read('i2')).toEqual({ staged: {}, drafts: {} })
	})

	it('fills what a stored value is missing', () => {
		localStorage.setItem('folio:interview:i1', JSON.stringify({ staged: { q1: { kind: 'accept' } } }))

		expect(createInterviewSessionAdapter().read('i1')).toEqual({ staged: { q1: { kind: 'accept' } }, drafts: {} })
	})

	it('reads a blank session from a corrupt value', () => {
		localStorage.setItem('folio:interview:i1', 'not json')

		expect(createInterviewSessionAdapter().read('i1')).toEqual({ staged: {}, drafts: {} })
	})

	it('does not throw when the store refuses a write', () => {
		const adapter = createInterviewSessionAdapter()
		const original = Storage.prototype.setItem
		Storage.prototype.setItem = () => {
			throw new Error('quota')
		}

		try {
			expect(() => adapter.write('i1', { staged: {}, drafts: {} })).not.toThrow()
		} finally {
			Storage.prototype.setItem = original
		}
	})
})
