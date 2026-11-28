// @vitest-environment jsdom
import { render } from 'lit'
import { describe, expect, it } from 'vitest'
import type { Doc } from '../../../domain/entities/doc.entity'
import { createDocRenderer } from './doc.renderer'

const DOC_AUTHOR = { id: 'doc-owner', name: 'Owner' }
const SUGGESTER = { id: 'suggester', name: 'Suggester' }
const BYSTANDER = { id: 'bystander', name: 'Bystander' }

const doc: Doc = {
	id: 'doc-1',
	anchor: { xpath: '//p', page: 'host/x', offsetRatio: { x: 0.5, y: 0.5 } },
	author: DOC_AUTHOR.id,
	content: 'the doc',
	corrections: [{ id: 'corr-1', author: SUGGESTER.id, content: 'a fix', status: 'pending', timestamp: 1 }],
	createdAt: 1,
}

const namer = (id: string | null) => (id === null ? 'Unknown' : id)

const actionsFor = (user: { id: string; name: string } | null) => {
	const host = document.createElement('div')
	const renderer = createDocRenderer(namer, user)
	render(renderer.renderDoc(doc, { x: 10, y: 10, exact: true }), host)

	return {
		accept: !!host.querySelector('[data-accept-correction]'),
		dismiss: !!host.querySelector('[data-dismiss-correction]'),
		deleteCorrection: !!host.querySelector('[data-delete-correction]'),
		deleteDoc: !!host.querySelector('[data-delete-doc]'),
	}
}

describe('correction actions', () => {
	it("offers accept and dismiss only to the doc's author", () => {
		expect(actionsFor(DOC_AUTHOR)).toMatchObject({ accept: true, dismiss: true })
		expect(actionsFor(SUGGESTER)).toMatchObject({ accept: false, dismiss: false })
		expect(actionsFor(BYSTANDER)).toMatchObject({ accept: false, dismiss: false })
	})

	it('offers delete only to the author of the suggestion', () => {
		expect(actionsFor(SUGGESTER).deleteCorrection).toBe(true)
		expect(actionsFor(DOC_AUTHOR).deleteCorrection).toBe(false)
		expect(actionsFor(BYSTANDER).deleteCorrection).toBe(false)
	})

	it("offers the doc's own delete only to its author", () => {
		expect(actionsFor(DOC_AUTHOR).deleteDoc).toBe(true)
		expect(actionsFor(SUGGESTER).deleteDoc).toBe(false)
	})

	it('offers nothing when nobody is signed in', () => {
		expect(actionsFor(null)).toEqual({
			accept: false,
			dismiss: false,
			deleteCorrection: false,
			deleteDoc: false,
		})
	})
})
