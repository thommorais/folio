import { Link } from '@tanstack/react-router'
import type { NeedsYouItem } from '@thom/folio-domain/core/domain/needs-you'
import { timeAgo } from '@thom/folio-domain/core/domain/time-ago'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useNeedsYou } from '@thom/folio-ui/app/use-needs-you'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Heading } from '@thom/folio-ui/components/ui/heading'

const KIND_LABEL: Record<NeedsYouItem['kind'], string> = {
	interview: 'Interview',
	handoff: 'Handoff',
	feedback: 'Feedback',
	run: 'Verify',
}

const ROW = 'hover:bg-accent/40 active:bg-accent/60 flex flex-col gap-1 px-4 py-3 transition-colors'

const Detail = ({ item, now }: { readonly item: NeedsYouItem; readonly now: Date }) => (
	<>
		<span className='flex items-center gap-3'>
			<Badge color='muted'>{KIND_LABEL[item.kind]}</Badge>
			<span className='min-w-0 flex-1 truncate text-sm'>{item.title}</span>
			{item.kind === 'interview' && (
				<span className='text-dim shrink-0 text-xs tabular-nums'>
					{item.count} open {item.count === 1 ? 'question' : 'questions'}
				</span>
			)}
		</span>
		<span className='text-dim truncate text-xs'>{item.preview}</span>
		<span className='text-dimmer flex gap-3 text-xs'>
			<span>{item.kind === 'run' ? item.where : item.project.name}</span>
			<time dateTime={item.at.toISOString()} title={item.at.toLocaleString()} className='tabular-nums'>
				{timeAgo(item.at, now)}
			</time>
		</span>
	</>
)

const Row = ({ item, now }: { readonly item: NeedsYouItem; readonly now: Date }) => {
	if (item.kind === 'run') {
		return (
			<Link to='/checks/$run' params={{ run: item.run }} data-row className={ROW}>
				<Detail item={item} now={now} />
			</Link>
		)
	}

	const { client, domain, slug } = item.project

	if (item.kind === 'interview') {
		return (
			<Link
				to='/$client/$domain/$slug/interview/$ticket'
				params={{ client, domain, slug, ticket: item.ticket }}
				data-row
				className={ROW}
			>
				<Detail item={item} now={now} />
			</Link>
		)
	}

	if (item.kind === 'handoff') {
		return (
			<Link
				to='/$client/$domain/$slug/tickets/$ticket'
				params={{ client, domain, slug, ticket: item.ticket }}
				data-row
				className={ROW}
			>
				<Detail item={item} now={now} />
			</Link>
		)
	}

	return (
		<Link to='/$client/$domain/$slug/feedback' params={{ client, domain, slug }} data-row className={ROW}>
			<Detail item={item} now={now} />
		</Link>
	)
}

const NeedsYou = () => {
	const state = useNeedsYou()
	const now = new Date()

	return (
		<div className='space-y-4'>
			<Heading>Needs you</Heading>

			{state.status === Status.Failed && <LoadError message={state.message} />}

			{state.status === Status.Ready && state.items.length === 0 && <EmptyState message='Nothing waits on you.' />}

			{state.status === Status.Ready && state.items.length > 0 && (
				<ul className='border-border divide-border divide-y border'>
					{state.items.map(item => (
						<li key={item.key}>
							<Row item={item} now={now} />
						</li>
					))}
				</ul>
			)}
		</div>
	)
}

export { NeedsYou }
