import { Link, useNavigate, useParams } from '@tanstack/react-router'
import { useSlugSync } from '@thom/folio-ui/routing/use-slug-sync'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Tag } from '@thom/folio-ui/components/issue/tag'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { useEntry } from '@thom/folio-ui/app/use-entry'
import { useIssueById } from '@thom/folio-ui/app/use-issue'
import type { Entry } from '@thom/folio-domain/core/domain/entry'
import { ENTRY_KIND_LABELS } from '@thom/folio-ui/pages/journal/kind-labels'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { Status } from '@thom/folio-domain/lib/async-status'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { ExternalRef } from '@thom/folio-ui/components/issue/external-ref'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

const formatDate = (date: Date): string =>
	date.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })

const EntryBody = ({ project, entry }: { readonly project: string; readonly entry: Entry }) => {
	const { client, domain } = useScope()
	const linked = useIssueById(useProjectRef(project), entry.issueId ?? '')
	const ticket = linked.status === Status.Ready ? linked.issue : undefined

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

	return <EntryBody key={state.entry.id} project={slug} entry={state.entry} />
}

export { JournalEntryDetail }
