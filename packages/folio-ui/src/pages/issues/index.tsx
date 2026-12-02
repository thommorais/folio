import { Link, useParams } from '@tanstack/react-router'
import { ChevronRight } from 'lucide-react'
import { useState } from 'react'
import { cn } from '@thom/libs/cn'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { useIssues } from '@thom/folio-ui/app/use-issues'
import type { IssueFilter } from '@thom/folio-domain/core/ports/issues'
import { MarkdownPreview } from '@thom/folio-ui/components/markdown/preview'
import { ISSUE_LINE_INSET, IssueLine } from '@thom/folio-ui/components/issue/issue-line'
import { TicketNote } from '@thom/folio-ui/components/issue/ticket-note'
import { Flash } from '@thom/folio-ui/components/motion/flash'
import { isTerminal, ISSUE_KIND, type Issue, type IssueStatus } from '@thom/folio-domain/core/domain/issue'
import { buildIssueTree, type IssueRow } from '@thom/folio-domain/core/domain/issue-tree'
import { Status } from '@thom/folio-domain/lib/async-status'
import { ticketsFilters, useListFilters } from '@thom/folio-ui/routing/list-filters'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import { IssueFilters } from './issue-filters'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { ExternalRef } from '@thom/folio-ui/components/issue/external-ref'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const INDENT = 22
// Vertical center of a nested row's title line, where the connector meets it.
const ELBOW = '1.25rem'

// Guides live in the row's left gutter rather than in the flow, so the title
// column keeps one offset per depth instead of drifting with the markup.
const Guides = ({ row }: { readonly row: IssueRow }) => {
	if (row.depth === 0) return null

	const trunk = (row.depth - 1) * INDENT + INDENT / 2

	return (
		// Guides run a pixel past the row on each side so the divider border
		// between rows does not read as a break in the line.
		<span aria-hidden className='pointer-events-none absolute -top-px -bottom-px left-0 w-0'>
			{row.guides.map((continues, level) =>
				continues ? (
					<span
						// Guides are positional; the level is the only identity they have.
						key={level}
						className='border-border absolute inset-y-0 border-l'
						style={{ left: level * INDENT + INDENT / 2 }}
					/>
				) : null,
			)}

			<span
				className='border-border absolute top-0 border-l'
				style={{ left: trunk, height: row.isLast ? ELBOW : '100%' }}
			/>

			<span className='border-border absolute w-2 border-t' style={{ left: trunk, top: ELBOW }} />
		</span>
	)
}

type Toggle = {
	readonly expanded: boolean
	readonly onToggle: () => void
}

const Row = ({
	row,
	project,
	toggle,
}: {
	readonly row: IssueRow
	readonly project: string
	readonly toggle?: Toggle
}) => {
	const { issue } = row
	const { client, domain } = useScope()
	const muted = isTerminal(issue.status) || row.isContext

	return (
		<article className='hover:bg-accent/40 active:bg-accent/60 has-focus-visible:bg-accent/40 relative transition-colors'>
			<Flash on={issue.updatedAt.getTime()} />
			<Guides row={row} />

			<div className='flex' style={{ paddingLeft: row.depth * INDENT }}>
				{toggle && (
					<button
						type='button'
						aria-expanded={toggle.expanded}
						aria-label={`${toggle.expanded ? 'Collapse' : 'Expand'} ${issue.childCount} sub-tickets`}
						onClick={toggle.onToggle}
						className='border-border text-dim hover:bg-accent hover:text-foreground focus-visible:ring-foreground relative z-10 flex w-10 shrink-0 items-start justify-center border-r pt-3 transition-colors outline-none focus-visible:ring-1 focus-visible:ring-inset'
					>
						<ChevronRight className={cn('size-4 transition-transform', toggle.expanded && 'rotate-90')} />
					</button>
				)}

				<div className='min-w-0 flex-1 px-4 py-2.5'>
					<IssueLine
						issue={row.isContext ? { ...issue, tags: [] } : issue}
						muted={muted}
						title={
							<span className='flex min-w-0 items-center gap-2'>
								<Link
									to='/$client/$domain/$slug/tickets/$ticket'
									params={{ client, domain, slug: project, ticket: issue.slug }}
									data-row
									className='truncate after:absolute after:inset-0'
								>
									{issue.title}
								</Link>
								{issue.childCount > 0 && (
									<Badge color='muted' title={`${issue.childCount} sub-tickets`} className='tabular-nums'>
										{issue.childCount}
									</Badge>
								)}
							</span>
						}
						extra={
							!row.isContext && (
								<>
									{issue.wayfinder && <Badge color='muted'>{issue.wayfinder}</Badge>}
									{issue.externalRef && <ExternalRef value={issue.externalRef} />}
								</>
							)
						}
					/>

					{!row.isContext && issue.note && (
						<TicketNote note={issue.note} at={issue.noteAt} className={cn('mt-1', ISSUE_LINE_INSET)} />
					)}

					{!row.isContext && issue.body && (
						<MarkdownPreview className={cn('mt-1 line-clamp-1 text-xs', ISSUE_LINE_INSET)}>
							{issue.body}
						</MarkdownPreview>
					)}
				</div>
			</div>
		</article>
	)
}

type TreeProps = {
	readonly issues: readonly Issue[]
	readonly context: readonly Issue[]
	readonly project: string
}

const Tree = ({ issues, context, project }: TreeProps) => {
	const rows = buildIssueTree(issues, { context })

	return (
		<div className='border-border border'>
			{rows.map((row, index) => (
				<div key={row.issue.id}>
					<div className={cn(index > 0 && row.depth === 0 && 'border-border border-t')}>
						<Row row={row} project={project} />
					</div>
				</div>
			))}
		</div>
	)
}

type NodeProps = {
	readonly issue: Issue
	readonly depth: number
	readonly isLast: boolean
	readonly guides: readonly boolean[]
	readonly project: string
	readonly filter: IssueFilter
}

const Node = ({ issue, depth, isLast, guides, project, filter }: NodeProps) => {
	const [expanded, setExpanded] = useState(false)

	const row: IssueRow = { issue, depth, isLast, isContext: false, guides }

	return (
		<>
			<Row
				row={row}
				project={project}
				toggle={issue.childCount > 0 ? { expanded, onToggle: () => setExpanded(open => !open) } : undefined}
			/>

			{expanded && (
				<Branch parent={issue.id} depth={depth + 1} guides={[...guides, !isLast]} project={project} filter={filter} />
			)}
		</>
	)
}

type BranchProps = {
	readonly parent: Issue['id']
	readonly depth: number
	readonly guides: readonly boolean[]
	readonly project: string
	readonly filter: IssueFilter
}

const Branch = ({ parent, depth, guides, project, filter }: BranchProps) => {
	const children = useIssues(useProjectRef(project), { ...filter, parentId: parent })

	if (children.status === Status.Loading) return null

	if (children.status === Status.Failed) {
		return (
			<div className='px-4 py-2.5' style={{ paddingLeft: 16 + depth * INDENT }}>
				<LoadError message={children.message} />
			</div>
		)
	}

	return children.issues.map((issue, index) => (
		<div key={issue.id} className='border-border border-t'>
			<Node
				issue={issue}
				depth={depth}
				isLast={index === children.issues.length - 1}
				guides={guides}
				project={project}
				filter={filter}
			/>
		</div>
	))
}

type RootsProps = {
	readonly issues: readonly Issue[]
	readonly project: string
	readonly filter: IssueFilter
}

const Roots = ({ issues, project, filter }: RootsProps) => (
	<div className='border-border border'>
		{issues.map((issue, index) => (
			<div key={issue.id}>
				<div className={cn(index > 0 && 'border-border border-t')}>
					<Node
						issue={issue}
						depth={0}
						isLast={index === issues.length - 1}
						guides={[]}
						project={project}
						filter={filter}
					/>
				</div>
			</div>
		))}
	</div>
)

type IssuesProps = {
	readonly emptyLabel: string
	readonly defaultStatuses?: readonly IssueStatus[]
}

const Issues = ({ emptyLabel, defaultStatuses }: IssuesProps) => {
	const { slug } = useParams({ strict: false }) as { readonly slug: string }
	const [search] = useListFilters(ticketsFilters)
	const statuses = search.archived ? search.statuses : (search.statuses ?? defaultStatuses)

	const filtered =
		search.q !== undefined ||
		search.statuses !== undefined ||
		search.tags !== undefined ||
		search.priority !== undefined ||
		search.archived !== undefined

	const state = useIssues(useProjectRef(slug), {
		kind: ISSUE_KIND.TICKET,
		status: statuses,
		priority: search.priority,
		tags: search.tags,
		search: search.q,
		archived: search.archived,
		sort: search.sort,
		roots: !filtered,
	})

	const everything = useIssues(
		useProjectRef(slug),
		{ kind: ISSUE_KIND.TICKET, sort: search.sort },
		{ skip: !filtered || search.archived === true },
	)

	const list = (() => {
		if (state.status === Status.Loading) return null

		if (state.status === Status.Failed) {
			return <LoadError message={state.message} />
		}

		if (state.issues.length === 0) {
			if (filtered) return <p className='text-dim text-sm'>No {emptyLabel} match.</p>

			return <EmptyState message={`No ${emptyLabel} yet.`} command={`folio ticket create "<title>" -p ${slug}`} />
		}

		if (!filtered) {
			return (
				<Roots
					issues={state.issues}
					project={slug}
					filter={{ kind: ISSUE_KIND.TICKET, status: statuses, sort: search.sort }}
				/>
			)
		}

		const context = !search.archived && everything.status === Status.Ready ? everything.issues : []

		return <Tree issues={state.issues} context={context} project={slug} />
	})()

	return (
		<div className='space-y-4'>
			<IssueFilters project={slug} defaultStatuses={defaultStatuses} />
			{list}
		</div>
	)
}

export { Issues }
