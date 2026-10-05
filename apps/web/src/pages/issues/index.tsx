import { Link, useParams, useSearch } from '@tanstack/react-router';
import { cn } from '@thom/libs/cn';
import { Badge } from '@thom/ui/badge';
import { useIssues } from '_/app/use-issues';
import { MarkdownPreview } from '_/components/markdown/preview';
import { ISSUE_LINE_INSET, IssueLine } from '_/components/issue/issue-line';
import { StaggerItem } from '_/components/motion/stagger';
import { Flash } from '_/components/motion/flash';
import { isTerminal, ISSUE_KIND, type Issue, type IssueStatus, type Priority } from '_/core/domain/issue';
import { buildIssueTree, type IssueRow } from '_/core/domain/issue-tree';
import type { IssueSortField, Sort } from '_/core/ports/sort';
import { Status } from '_/lib/async-status';
import { useScope } from '_/routing/use-scope';
import { EmptyState } from '_/components/empty-state';
import { IssueFilters } from './issue-filters';
import { LoadError } from '_/components/load-error';
import { ExternalRef } from '_/components/issue/external-ref';

type IssuesSearch = {
	readonly statuses?: readonly IssueStatus[]
	readonly priority?: Priority
	readonly tags?: readonly string[]
	readonly q?: string
	readonly archived?: true
	readonly sort?: Sort<IssueSortField>
}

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

const Row = ({
	row,
	project,
}: {
	readonly row: IssueRow
	readonly project: string
}) => {
	const { issue } = row
	const { client, domain } = useScope()
	const muted = isTerminal(issue.status) || row.isContext

	return (
		<article className='hover:bg-accent/40 active:bg-accent/60 has-focus-visible:bg-accent/40 relative px-4 py-2.5 transition-colors'>
			<Flash on={issue.updatedAt.getTime()} />
			<Guides row={row} />

			<div style={{ paddingLeft: row.depth * INDENT }}>
				<IssueLine
					issue={row.isContext ? { ...issue, tags: [] } : issue}
					muted={muted}
					title={
						<Link
							to='/$client/$domain/$slug/tickets/$ticket'
							params={{ client, domain, slug: project, ticket: issue.slug }}
							data-row
							className='after:absolute after:inset-0'
						>
							{issue.title}
						</Link>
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

				{!row.isContext && issue.body && (
					<MarkdownPreview className={cn('mt-1 line-clamp-1 text-xs', ISSUE_LINE_INSET)}>{issue.body}</MarkdownPreview>
				)}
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
				<StaggerItem key={row.issue.id} index={index}>
					<div className={cn(index > 0 && row.depth === 0 && 'border-border border-t')}>
						<Row row={row} project={project} />
					</div>
				</StaggerItem>
			))}
		</div>
	)
}

type IssuesProps = {
	readonly emptyLabel: string
	readonly defaultStatuses?: readonly IssueStatus[]
}

const Issues = ({ emptyLabel, defaultStatuses }: IssuesProps) => {
	const { slug } = useParams({ strict: false }) as { readonly slug: string }
	const search = useSearch({ strict: false }) as IssuesSearch
	const statuses = search.archived ? search.statuses : (search.statuses ?? defaultStatuses)

	const state = useIssues(slug, {
		kind: ISSUE_KIND.TICKET,
		status: statuses,
		priority: search.priority,
		tags: search.tags,
		search: search.q,
		archived: search.archived,
		sort: search.sort,
	})

	const filtered =
		search.q !== undefined ||
		search.statuses !== undefined ||
		search.tags !== undefined ||
		search.priority !== undefined ||
		search.archived !== undefined
	const narrowed = filtered || statuses !== undefined

	const everything = useIssues(slug, { kind: ISSUE_KIND.TICKET, sort: search.sort })

	const list = (() => {
		if (state.status === Status.Loading) return null

		if (state.status === Status.Failed) {
			return <LoadError message={state.message} />
		}

		if (state.issues.length === 0) {
			if (filtered) return <p className='text-dim text-sm'>No {emptyLabel} match.</p>

			return <EmptyState message={`No ${emptyLabel} yet.`} command={`folio ticket create "<title>" -p ${slug}`} />
		}

		const context = narrowed && !search.archived && everything.status === Status.Ready ? everything.issues : []

		return <Tree issues={state.issues} context={context} project={slug} />
	})()

	return (
		<div className='space-y-4'>
			<IssueFilters project={slug} defaultStatuses={defaultStatuses} />
			{list}
		</div>
	)
}

export { Issues };
