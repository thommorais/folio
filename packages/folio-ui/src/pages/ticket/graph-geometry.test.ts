import { describe, expect, it } from 'vitest'
import { NODE, columnsFor, place, widthFor, type Box, type Point } from './graph-geometry'
import type { Graph, PlacedNode } from '@thom/folio-domain/core/domain/graph'
import { LINK_KIND, type Issue, type IssueId } from '@thom/folio-domain/core/domain/issue'

const issue = (id: string, over: Partial<Issue> = {}): Issue =>
	({
		id: id as IssueId,
		projectId: 'p1',
		parentId: undefined,
		slug: id,
		title: id,
		body: '',
		status: 'open',
		priority: 'medium',
		assignee: undefined,
		tags: [],
		externalRef: '',
		dependsOn: [],
		relatedTo: [],
		blocked: false,
		wayfinder: undefined,
		createdBy: undefined,
		createdAt: new Date('2026-01-01'),
		updatedAt: new Date('2026-01-01'),
		...over,
	}) as Issue

const node = (id: string, rank: number, order: number): PlacedNode => ({ issue: issue(id), rank, order })

const graph = (nodes: readonly PlacedNode[], edges: Graph['edges'] = []): Graph => ({ nodes, edges })

describe('place', () => {
	it('puts a lone node at the origin of the canvas', () => {
		const { boxes } = place(graph([node('a', 0, 0)]))

		expect(boxes[0]?.x).toBe(0)
		expect(boxes[0]?.y).toBe(0)
	})

	it('drops each rank below the one above it', () => {
		const { boxes } = place(graph([node('a', 0, 0), node('b', 1, 0)]))
		const y = new Map(boxes.map(box => [box.id, box.y]))

		expect(y.get('b' as IssueId)).toBeGreaterThan(y.get('a' as IssueId) ?? 0)
	})

	it('spreads nodes on one rank across, not down', () => {
		const { boxes } = place(graph([node('a', 0, 0), node('b', 0, 1)]))

		expect(boxes[0]?.y).toBe(boxes[1]?.y)
		expect(boxes[1]?.x).toBeGreaterThan(boxes[0]?.x ?? 0)
	})

	it('centres a short rank against a wider one', () => {
		// One node above three: it should sit over the middle of them, not hug
		// the left edge.
		const { boxes, width } = place(graph([node('top', 0, 0), node('a', 1, 0), node('b', 1, 1), node('c', 1, 2)]))
		const top = boxes.find(box => box.id === 'top')

		expect((top?.x ?? 0) + NODE.width / 2).toBeCloseTo(width / 2)
	})

	it('sizes the canvas to hold every node', () => {
		const { boxes, width, height } = place(graph([node('a', 0, 0), node('b', 1, 1)]))

		for (const box of boxes) {
			expect(box.x + NODE.width).toBeLessThanOrEqual(width)
			expect(box.y + NODE.height).toBeLessThanOrEqual(height)
		}
	})

	it('routes an edge from the bottom of one node to the top of the other', () => {
		const { lines } = place(
			graph([node('a', 0, 0), node('b', 1, 0)], [{ from: 'a' as IssueId, to: 'b' as IssueId, kind: 'parent' }]),
		)

		expect(lines).toHaveLength(1)
		expect(lines[0]?.from.y).toBeLessThan(lines[0]?.to.y ?? 0)
	})

	it('drops an edge whose end was never placed', () => {
		const { lines } = place(
			graph([node('a', 0, 0)], [{ from: 'a' as IssueId, to: 'ghost' as IssueId, kind: 'blocks' }]),
		)

		expect(lines).toEqual([])
	})

	it('keeps the edge kind so it can be drawn differently', () => {
		const { lines } = place(
			graph([node('a', 0, 0), node('b', 1, 0)], [{ from: 'a' as IssueId, to: 'b' as IssueId, kind: 'blocks' }]),
		)

		expect(lines[0]?.kind).toBe('blocks')
	})

	it('routes an unwrapped edge through the gap below its source', () => {
		const { lines } = place(
			graph([node('a', 0, 0), node('b', 1, 1)], [{ from: 'a' as IssueId, to: 'b' as IssueId, kind: 'blocks' }]),
		)
		const points = lines[0]?.points ?? []

		expect(points[0]).toEqual(lines[0]?.from)
		expect(points.at(-1)).toEqual(lines[0]?.to)
		expect(points[1]?.y).toBe((lines[0]?.from.y ?? 0) + NODE.gapY / 2)
	})

	it('has nothing to place for an empty graph', () => {
		const { boxes, lines, width, height } = place(graph([]))

		expect(boxes).toEqual([])
		expect(lines).toEqual([])
		expect(width).toBe(0)
		expect(height).toBe(0)
	})
})

describe('place with a column limit', () => {
	const row = (count: number, rank = 1): readonly PlacedNode[] =>
		Array.from({ length: count }, (_, order) => node(`n${rank}-${order}`, rank, order))

	it('never grows wider than the columns it was given', () => {
		const { boxes, width } = place(graph([node('top', 0, 0), ...row(12)]), 4)

		expect(width).toBeLessThanOrEqual(widthFor(4))

		for (const box of boxes) expect(box.x + NODE.width).toBeLessThanOrEqual(width)
	})

	it('wraps a wide rank onto lines below each other', () => {
		const { boxes } = place(graph(row(6)), 4)
		const ys = [...new Set(boxes.map(box => box.y))]

		expect(ys).toHaveLength(2)
		expect(boxes.filter(box => box.y === ys[0])).toHaveLength(4)
	})

	it('starts the next rank below the last line of a wrapped one', () => {
		const { boxes } = place(graph([...row(6, 0), node('next', 1, 0)]), 4)
		const next = boxes.find(box => box.id === 'next')
		const lowest = Math.max(...boxes.filter(box => box.id !== 'next').map(box => box.y))

		expect(next?.y).toBeGreaterThan(lowest)
	})

	it('lines the columns up across ranks so the gaps between them stay clear', () => {
		const { boxes } = place(graph([node('top', 0, 0), ...row(6)]), 4)
		const xs = new Set(boxes.map(box => box.x))

		expect(xs.size).toBe(4)
	})

	it('routes an edge through the column gaps, never across a box', () => {
		const nodes = [node('top', 0, 0), ...row(9)]
		const edges = row(9).map(child => ({ from: 'top' as IssueId, to: child.issue.id, kind: LINK_KIND.PARENT }))
		const { boxes, lines } = place(graph(nodes, edges), 4)

		const crosses = (a: Point, b: Point, box: Box): boolean => {
			const [left, right] = [Math.min(a.x, b.x), Math.max(a.x, b.x)]
			const [top, bottom] = [Math.min(a.y, b.y), Math.max(a.y, b.y)]

			return left < box.x + NODE.width && right > box.x && top < box.y + NODE.height && bottom > box.y
		}

		for (const line of lines) {
			for (const [index, point] of line.points.slice(1).entries()) {
				const start = line.points[index] as Point

				for (const box of boxes) {
					if (line.between.includes(box.id)) continue

					expect(crosses(start, point, box), `${line.id} crosses ${box.id}`).toBe(false)
				}
			}
		}
	})
})

describe('columnsFor', () => {
	it('fits as many columns as the width holds', () => {
		expect(columnsFor(widthFor(5))).toBe(5)
		expect(columnsFor(widthFor(5) - 1)).toBe(4)
	})

	it('keeps at least one column on a narrow screen', () => {
		expect(columnsFor(10)).toBe(1)
	})
})
