import type { AnchorPort, AnchorTarget, ResolvedPin } from '../../application/ports/anchor.port'
import { createXPathPathService } from '../../domain/services/xpath-path.service'
import type { PinAnchor } from '../../domain/value-objects/pin-anchor.vo'

const CONTROL_SELECTOR = 'a, button, label, summary, [role="button"], [role="link"]'

const isUsableId = (id: string): boolean => id.length > 0 && !/["']/.test(id)

const indexAmongTypeSiblings = (element: Element): number => {
	const siblings = Array.from(element.parentElement?.children ?? []).filter(child => child.tagName === element.tagName)

	return siblings.length > 1 ? siblings.indexOf(element) + 1 : 0
}

const segmentFor = (element: Element): string => {
	const tagName = element.tagName.toLowerCase()
	const index = indexAmongTypeSiblings(element)

	return index > 0 ? `${tagName}[${index}]` : tagName
}

const buildXPath = (element: Element): string => {
	if (isUsableId(element.id)) return `//*[@id="${element.id}"]`

	const segments: string[] = []
	let current: Element | null = element

	while (current) {
		if (current !== element && isUsableId(current.id)) {
			return `//*[@id="${current.id}"]/${segments.join('/')}`
		}

		if (current.tagName.toLowerCase() === 'html') {
			segments.unshift('html')
			break
		}

		segments.unshift(segmentFor(current))
		current = current.parentElement
	}

	return `/${segments.join('/')}`
}

/**
 * Attributes a click to the element a reviewer means. Graphics inside a control
 * (an icon in a button) resolve to the control, so the pin survives icon swaps
 * and covers the box being reviewed rather than a 24px glyph.
 */
const meaningfulTarget = (element: Element): Element => {
	const svgRoot = element.closest('svg')
	const candidate = svgRoot ?? element

	const graphic = candidate.tagName.toLowerCase()
	if (graphic === 'svg' || graphic === 'img' || graphic === 'picture' || graphic === 'path') {
		const control = candidate.closest(CONTROL_SELECTOR)
		if (control) return control

		const parent = candidate.parentElement
		if (parent && parent.children.length === 1) return parent
	}

	return candidate
}

const evaluate = (xpath: string): Element | null => {
	try {
		const node = document.evaluate(xpath, document, null, XPathResult.FIRST_ORDERED_NODE_TYPE, null).singleNodeValue

		return node?.nodeType === Node.ELEMENT_NODE ? (node as Element) : null
	} catch {
		return null
	}
}

const isRenderable = (element: Element): boolean => {
	const rect = element.getBoundingClientRect()
	return rect.width > 0 || rect.height > 0
}

export const createXPathAnchorAdapter = (): AnchorPort => {
	const paths = createXPathPathService()

	return {
		describe: (element: Element, clientX: number, clientY: number): AnchorTarget => {
			const target = meaningfulTarget(element)
			const rect = target.getBoundingClientRect()

			return {
				xpath: buildXPath(target),
				offsetRatio: {
					x: rect.width > 0 ? (clientX - rect.left) / rect.width : 0.5,
					y: rect.height > 0 ? (clientY - rect.top) / rect.height : 0.5,
				},
			}
		},

		locate: (anchor: PinAnchor): ResolvedPin | null => {
			const candidates = paths.candidates(anchor.xpath)

			for (const [index, candidate] of candidates.entries()) {
				const element = evaluate(candidate)
				if (!element || !isRenderable(element)) continue

				const rect = element.getBoundingClientRect()
				const exact = index === 0

				return {
					x: rect.left + window.scrollX + anchor.offsetRatio.x * rect.width,
					y: rect.top + window.scrollY + anchor.offsetRatio.y * rect.height,
					exact,
				}
			}

			return null
		},
	}
}
