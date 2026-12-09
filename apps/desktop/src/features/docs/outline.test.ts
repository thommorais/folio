import { describe, expect, it } from 'vitest'
import { outlineOf } from './outline'

describe('outlineOf', () => {
	it('collects headings with their depth and anchor', () => {
		const outline = outlineOf('# Title\n\nIntro\n\n## Ports and adapters\n\n### Details')

		expect(outline).toEqual([
			{ depth: 1, text: 'Title', id: 'title' },
			{ depth: 2, text: 'Ports and adapters', id: 'ports-and-adapters' },
			{ depth: 3, text: 'Details', id: 'details' },
		])
	})

	it('ignores headings inside code fences', () => {
		expect(outlineOf('```\n## not a heading\n```\n## real')).toEqual([{ depth: 2, text: 'real', id: 'real' }])
	})

	it('strips markdown emphasis from the text', () => {
		expect(outlineOf('## **Bold** and `code`')).toEqual([{ depth: 2, text: 'Bold and code', id: 'bold-and-code' }])
	})
})
