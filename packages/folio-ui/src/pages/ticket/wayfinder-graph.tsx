import { useNavigate } from '@tanstack/react-router'
import { cn } from '@thom/libs/cn'
import { useCallback, useState, type RefCallback } from 'react'
import { layout, subtreeOf } from '@thom/folio-domain/core/domain/graph'
import { connectedTo } from '@thom/folio-domain/core/domain/graph-path'
import { LINK_KIND, type Issue, type IssueId } from '@thom/folio-domain/core/domain/issue'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { columnsFor, place, type Line } from './graph-geometry'
import { GraphNode } from './graph-node'
import { openBlockers } from '@thom/folio-domain/core/domain/blocked'

type Props = {
	readonly project: string
	readonly mapId: IssueId
	readonly issues: readonly Issue[]
}

const pathOf = (line: Line): string => {
	if (line.kind === LINK_KIND.RELATES) {
		const lift = Math.max(24, Math.abs(line.to.x - line.from.x) / 3)
		return `M ${line.from.x} ${line.from.y} C ${line.from.x + lift} ${line.from.y}, ${line.to.x - lift} ${line.to.y}, ${line.to.x} ${line.to.y}`
	}

	return line.points.map((point, index) => `${index === 0 ? 'M' : 'L'} ${point.x} ${point.y}`).join(' ')
}

const useColumns = (): [RefCallback<HTMLDivElement>, number | undefined] => {
	const [columns, setColumns] = useState<number | undefined>(undefined)

	const ref = useCallback((el: HTMLDivElement | null) => {
		if (el === null || typeof ResizeObserver === 'undefined') return

		const observer = new ResizeObserver(([entry]) => {
			if (entry !== undefined) setColumns(columnsFor(entry.contentRect.width))
		})

		observer.observe(el)

		return () => observer.disconnect()
	}, [])

	return [ref, columns]
}

const WayfinderGraph = ({ project, mapId, issues }: Props) => {
	const navigate = useNavigate()
	const { client, domain } = useScope()
	const [focus, setFocus] = useState<IssueId | undefined>(undefined)
	const [measure, columns] = useColumns()

	const full = layout(subtreeOf(issues, mapId))

	// A node reached by a blocker is already placed by that edge. Drawing the
	// parent as well says nothing more and, on a map where everything shares
	// one parent, is most of the ink.
	const blocked = new Set(full.edges.filter(edge => edge.kind === LINK_KIND.BLOCKS).map(edge => edge.to))

	const graph = {
		...full,
		edges: full.edges.filter(edge => edge.kind !== LINK_KIND.PARENT || !blocked.has(edge.to)),
	}

	const { boxes, lines, width, height } = place(graph, columns)

	if (boxes.length === 0) return null

	const lit = focus === undefined ? undefined : connectedTo(graph.edges, focus)
	const dims = (id: IssueId) => lit !== undefined && !lit.has(id)

	return (
		<div ref={measure} className='pb-2'>
			<svg
				viewBox={`0 0 ${width} ${height}`}
				width={width}
				height={height}
				className='text-foreground max-w-none'
				role='img'
				aria-label='Map of this ticket and the work under it'
			>
				<defs>
					<pattern id='blocked-hatch' width={6} height={6} patternUnits='userSpaceOnUse' patternTransform='rotate(45)'>
						<rect width={6} height={6} className='fill-background' />
						<line x1={0} y1={0} x2={0} y2={6} className='stroke-border' strokeWidth={2} />
					</pattern>

					<marker id='blocks-arrow' viewBox='0 0 8 8' refX={7} refY={4} markerWidth={5} markerHeight={5} orient='auto'>
						<path d='M 0 0 L 8 4 L 0 8 z' className='fill-foreground' />
					</marker>
				</defs>

				{lines.map(line => (
					<path
						key={line.id}
						d={pathOf(line)}
						fill='none'
						className={cn(
							'transition-opacity',
							line.kind === LINK_KIND.BLOCKS ? 'stroke-foreground' : 'stroke-border',
							(dims(line.between[0]) || dims(line.between[1])) && 'opacity-20',
						)}
						strokeWidth={1}
						// A relation is a weaker claim than a dependency, so it is
						// drawn as a hint rather than a line.
						strokeDasharray={line.kind === LINK_KIND.RELATES ? '2 3' : undefined}
						markerEnd={line.kind === LINK_KIND.BLOCKS ? 'url(#blocks-arrow)' : undefined}
					/>
				))}

				{boxes.map(box => (
					<g
						key={box.id}
						className='cursor-pointer'
						onClick={() =>
							void navigate({
								to: '/$client/$domain/$slug/tickets/$ticket',
								params: { client, domain, slug: project, ticket: box.issue.slug },
							})
						}
					>
						<GraphNode
							issue={box.issue}
							x={box.x}
							y={box.y}
							dimmed={dims(box.id)}
							waiting={openBlockers(box.issue, issues)}
							onFocus={setFocus}
						/>
					</g>
				))}
			</svg>

			<p className='text-dimmer mt-2 text-xs'>
				Fill is the status: hatched is blocked, dashed is cancelled. An arrow points from a blocker to what it holds up;
				a dotted line is a relation. Hover a node to see only what it touches.
			</p>
		</div>
	)
}

export { WayfinderGraph }
