import type { Edge, Graph } from '@thom/folio-domain/core/domain/graph'
import { LINK_KIND, type Issue, type IssueId, type LinkKind } from '@thom/folio-domain/core/domain/issue'

const NODE = {
	width: 200,
	height: 56,
	gapX: 32,
	gapY: 52,
	lineGap: 20,
} as const

const PAD = NODE.gapX / 2

type Box = {
	readonly id: IssueId
	readonly issue: Issue
	readonly x: number
	readonly y: number
}

type Point = { readonly x: number; readonly y: number }

type Line = {
	readonly id: string
	readonly kind: LinkKind
	readonly from: Point
	readonly to: Point
	readonly between: readonly [IssueId, IssueId]
	readonly points: readonly Point[]
}

type Placed = {
	readonly boxes: readonly Box[]
	readonly lines: readonly Line[]
	readonly width: number
	readonly height: number
}

const rowWidth = (count: number): number => count * NODE.width + (count - 1) * NODE.gapX

const widthFor = (columns: number): number => PAD + rowWidth(columns)

const columnsFor = (width: number): number =>
	Math.max(1, Math.floor((width - PAD + NODE.gapX) / (NODE.width + NODE.gapX)))

// An edge leaves the bottom edge of its source and arrives at the top of its
// target, so the arrowhead always meets the box square rather than at a corner.
const exit = (box: Box): Point => ({ x: box.x + NODE.width / 2, y: box.y + NODE.height })

const entry = (box: Box): Point => ({ x: box.x + NODE.width / 2, y: box.y })

// A relation joins two nodes that often share a rank, where bottom-to-top would
// double back on itself. It runs side to side instead.
const sideways = (from: Box, to: Box): readonly [Point, Point] => {
	const [left, right] = from.x <= to.x ? [from, to] : [to, from]

	return [
		{ x: left.x + NODE.width, y: left.y + NODE.height / 2 },
		{ x: right.x, y: right.y + NODE.height / 2 },
	]
}

const endpoints = (edge: Edge, from: Box, to: Box): readonly [Point, Point] => {
	if (edge.kind === LINK_KIND.RELATES) return sideways(from, to)

	return from.y <= to.y ? [exit(from), entry(to)] : [entry(from), exit(to)]
}

const elbow = (from: Point, to: Point): readonly Point[] => {
	const turn = from.y + NODE.gapY / 2

	return [from, { x: from.x, y: turn }, { x: to.x, y: turn }, to]
}

const channel = (from: Box, to: Box, gapBelow: number): readonly [Point, Point, readonly Point[]] => {
	const start = exit(from)
	const turn = from.y + NODE.height + gapBelow / 2
	const lane = to.x - NODE.gapX / 2
	const end = { x: to.x, y: to.y + NODE.height / 2 }

	return [start, end, [start, { x: start.x, y: turn }, { x: lane, y: turn }, { x: lane, y: end.y }, end]]
}

const byRank = (graph: Graph): ReadonlyMap<number, Graph['nodes']> => {
	const ranks = new Map<number, Graph['nodes']>()

	for (const node of graph.nodes) {
		const bucket = ranks.get(node.rank)
		ranks.set(node.rank, bucket === undefined ? [node] : [...bucket, node])
	}

	return new Map([...ranks.entries()].sort(([a], [b]) => a - b))
}

const centred = (ranks: ReadonlyMap<number, Graph['nodes']>): Box[] => {
	const widest = Math.max(...[...ranks.values()].map(bucket => rowWidth(bucket.length)))

	const boxes: Box[] = []

	for (const [rank, bucket] of ranks) {
		// Each rank is centred against the widest one, so a single node above a
		// row of four sits over the middle of them.
		const offset = (widest - rowWidth(bucket.length)) / 2

		for (const node of bucket) {
			boxes.push({
				id: node.issue.id,
				issue: node.issue,
				x: offset + node.order * (NODE.width + NODE.gapX),
				y: rank * (NODE.height + NODE.gapY),
			})
		}
	}

	return boxes
}

const wrapped = (ranks: ReadonlyMap<number, Graph['nodes']>, columns: number): [Box[], Map<IssueId, number>] => {
	const boxes: Box[] = []
	const gapBelow = new Map<IssueId, number>()
	let y = 0

	for (const bucket of ranks.values()) {
		const ordered = [...bucket].sort((a, b) => a.order - b.order)
		const lines = Math.ceil(ordered.length / columns)

		for (const [index, node] of ordered.entries()) {
			const line = Math.floor(index / columns)

			boxes.push({
				id: node.issue.id,
				issue: node.issue,
				x: PAD + (index % columns) * (NODE.width + NODE.gapX),
				y: y + line * (NODE.height + NODE.lineGap),
			})
			gapBelow.set(node.issue.id, line === lines - 1 ? NODE.gapY : NODE.lineGap)
		}

		y += lines * NODE.height + (lines - 1) * NODE.lineGap + NODE.gapY
	}

	return [boxes, gapBelow]
}

const place = (graph: Graph, columns = Number.POSITIVE_INFINITY): Placed => {
	if (graph.nodes.length === 0) return { boxes: [], lines: [], width: 0, height: 0 }

	const ranks = byRank(graph)
	const wraps = Math.max(...[...ranks.values()].map(bucket => bucket.length)) > columns
	const [boxes, gapBelow] = wraps ? wrapped(ranks, columns) : [centred(ranks), new Map<IssueId, number>()]

	const byId = new Map(boxes.map(box => [box.id, box]))

	const lines: Line[] = []

	for (const edge of graph.edges) {
		const from = byId.get(edge.from)
		const to = byId.get(edge.to)

		if (from === undefined || to === undefined) continue

		const [start, end, points] =
			edge.kind === LINK_KIND.RELATES
				? [...sideways(from, to), undefined]
				: wraps
					? channel(from, to, gapBelow.get(from.id) ?? NODE.gapY)
					: [...endpoints(edge, from, to), undefined]

		lines.push({
			id: `${edge.kind}:${edge.from}:${edge.to}`,
			kind: edge.kind,
			from: start,
			to: end,
			between: [edge.from, edge.to],
			points: points ?? (edge.kind === LINK_KIND.RELATES ? [start, end] : elbow(start, end)),
		})
	}

	// Measured from the boxes rather than the widest rank: a node whose order
	// leaves a gap on its own rank still has to fit on the canvas.
	const right = Math.max(...boxes.map(box => box.x)) + NODE.width
	const depth = Math.max(...boxes.map(box => box.y)) + NODE.height

	return { boxes, lines, width: right, height: depth }
}

export { NODE, columnsFor, place, widthFor }
export type { Box, Line, Placed, Point }
