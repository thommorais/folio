// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from 'vitest'
import { createPinAnchor } from '../../domain/value-objects/pin-anchor.vo'
import { createXPathAnchorAdapter } from './xpath-anchor.adapter'

const rect = (el: Element, box: { x: number; y: number; w: number; h: number }): void => {
	el.getBoundingClientRect = () =>
		({ left: box.x, top: box.y, width: box.w, height: box.h, right: box.x + box.w, bottom: box.y + box.h }) as DOMRect
}

describe('describe -> locate round trip', () => {
	let first: HTMLElement
	let second: HTMLElement

	beforeEach(() => {
		document.body.innerHTML = '<section><p id="first">one</p><p id="second">two</p></section>'
		first = document.getElementById('first') as HTMLElement
		second = document.getElementById('second') as HTMLElement
		rect(first, { x: 0, y: 0, w: 200, h: 50 })
		rect(second, { x: 0, y: 100, w: 200, h: 50 })
	})

	it('re-anchoring to a different element resolves to that element, not the original', () => {
		const anchors = createXPathAnchorAdapter()

		const original = anchors.describe(first, 100, 25)
		const dropped = anchors.describe(second, 100, 125)
		expect(dropped.xpath).not.toBe(original.xpath)

		const located = anchors.locate(createPinAnchor(dropped.xpath, dropped.offsetRatio, '/home'))
		expect(located).not.toBeNull()
		expect(located?.y).toBeCloseTo(125, 0)
		expect(located?.exact).toBe(true)
	})

	it('keeps the drop offset within the new element', () => {
		const anchors = createXPathAnchorAdapter()
		const dropped = anchors.describe(second, 50, 110)

		expect(dropped.offsetRatio.x).toBeCloseTo(0.25, 2)
		expect(dropped.offsetRatio.y).toBeCloseTo(0.2, 2)
	})

	it('never produces an anchor pointing at a widget pin', () => {
		const anchors = createXPathAnchorAdapter()
		const pin = document.createElement('button')
		pin.setAttribute('data-pin-id', 't1')
		document.body.appendChild(pin)
		rect(pin, { x: 0, y: 0, w: 32, h: 32 })

		// A drop must be described against page content; if the hit test ever
		// returns a pin, the resulting anchor is meaningless.
		const dropped = anchors.describe(second, 100, 125)
		expect(dropped.xpath).not.toContain('button')
	})
})
