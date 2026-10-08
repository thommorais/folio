import { Link, useNavigate, useParams } from '@tanstack/react-router'
import { useSlugSync } from '_/routing/use-slug-sync'
import { RecordGone } from '_/components/record/record-gone'
import { Badge } from '@thom/ui/badge'
import { Tag } from '_/components/issue/tag'
import { Heading } from '@thom/ui/heading'
import { Markdown } from '_/components/markdown'
import { useEntry } from '_/app/use-entry'
import { useIssues } from '_/app/use-issues'
import type { Entry } from '_/core/domain/entry'
import { ENTRY_KIND_LABELS } from '_/pages/journal/kind-labels'
import { useScope } from '_/routing/use-scope'
import { Status } from '_/lib/async-status'
import { LoadError } from '_/components/load-error'
import { ExternalRef } from '_/components/issue/external-ref'
import { useProjectRef } from '_/routing/use-project-ref'

const formatDate = (date: Date): string =>
	date.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })

const EntryBody = ({ project, entry }: { readonly project: string; readonly entry: Entry }) => {
	const { client, domain } = useScope()
	const tickets = useIssues(useProjectRef(project), {})
	const ticket =
		entry.issueId !== undefined && tickets.status === Status.Ready
			? tickets.issues.find(candidate => candidate.id === entry.issueId)
			: undefined

	return (
		<article className='space-y-8'>
			<header className='space-y-3'>
				<Heading>{entry.title}</Heading>

				<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
					<Badge color='muted'>{ENTRY_KIND_LABELS[entry.kind]}</Badge>
					<span className='font-mono'>{entry.slug}</span>
					<span>{formatDate(entry.createdAt)}</span>
					{entry.branch && <span className='font-mono'>{entry.branch}</span>}
					{entry.pr && <span className='font-mono'>#{entry.pr}</span>}
					{entry.externalRef && <ExternalRef value={entry.externalRef} />}
					{entry.tags.map(tag => (
						<Tag key={tag} tag={tag} />
					))}
				</div>

				{ticket !== undefined && (
					<div className='text-dimmer text-xs'>
						<span>
							under{' '}
							<Link
								to='/$client/$domain/$slug/tickets/$ticket'
								params={{ client, domain, slug: project, ticket: ticket.slug }}
								className='hover:text-foreground underline underline-offset-2 transition-colors'
							>
								{ticket.title}
							</Link>
						</span>
					</div>
				)}
			</header>

			{entry.body ? <Markdown>{entry.body}</Markdown> : <p className='text-dim text-sm'>This entry is empty.</p>}
		</article>
	)
}

const JournalEntryDetail = () => {
	const { client, domain, slug, entry } = useParams({ from: '/_authenticated/$client/$domain/$slug/journal/$entry' })
	const state = useEntry(useProjectRef(slug), entry)

	const navigate = useNavigate()

	useSlugSync({
		current: entry,
		record: state.status === Status.Ready ? state.entry : undefined,
		rename: renamed =>
			void navigate({
				to: '/$client/$domain/$slug/journal/$entry',
				params: { client, domain, slug, entry: renamed },
				replace: true,
			}),
	})

	if (state.status === Status.Idle || state.status === Status.Loading) {
		return null
	}

	if (state.status === Status.Gone) {
		return (
			<RecordGone title={state.title}>
				<Link to='/$client/$domain/$slug/journal' params={{ client, domain, slug }} className='text-sm underline'>
					Back to the journal
				</Link>
			</RecordGone>
		)
	}

	if (state.status === Status.Failed) {
		return <LoadError message={state.message} />
	}

	return <EntryBody project={slug} entry={state.entry} />
}

export { JournalEntryDetail }
