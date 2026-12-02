import { Link } from '@tanstack/react-router'
import type { NeedsYouItem } from '@thom/folio-domain/core/domain/needs-you'
import { timeAgo } from '@thom/folio-domain/core/domain/time-ago'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useCopy } from '@thom/folio-ui/app/use-copy'
import { NeedsYouProvider, useNeedsYouFeed, type NeedsYouFeed } from '@thom/folio-ui/app/needs-you-feed'
import { EmptyState } from '@thom/folio-ui/components/empty-state'
import { LoadError } from '@thom/folio-ui/components/load-error'
import { Badge } from '@thom/folio-ui/components/ui/badge'
import { Heading } from '@thom/folio-ui/components/ui/heading'

const KIND_LABEL: Record<NeedsYouItem['kind'], string> = {
	interview: 'Interview',
	handoff: 'Handoff',
	feedback: 'Feedback',
	run: 'Verify',
	review: 'Review',
}

const ROW = 'hover:bg-accent/40 active:bg-accent/60 flex flex-col gap-1 px-4 py-3 transition-colors'

type RowProps = { readonly item: NeedsYouItem; readonly now: Date; readonly unread: boolean; readonly onOpen: () => void }

const Detail = ({ item, now, unread }: Omit<RowProps, 'onOpen'>) => (
	<>
		<span className='flex items-center gap-3'>
			<Badge color='muted'>{KIND_LABEL[item.kind]}</Badge>
			{item.kind === 'handoff' && item.failed && <Badge color='destructive'>Failed</Badge>}
			{unread && <span role='img' aria-label='Unread' className='bg-foreground size-1.5 shrink-0 rounded-full' />}
			<span className={`min-w-0 flex-1 truncate text-sm ${unread ? 'font-medium' : 'text-dim'}`}>{item.title}</span>
			{item.kind === 'interview' && (
				<span className='text-dim shrink-0 text-xs tabular-nums'>
					{item.count} open {item.count === 1 ? 'question' : 'questions'}
				</span>
			)}
		</span>
		<span className='text-dim truncate text-xs'>{item.preview}</span>
		{item.kind === 'review' && <code className='text-dim truncate font-mono text-xs'>{item.command}</code>}
		<span className='text-dimmer flex gap-3 text-xs'>
			<span>{item.kind === 'run' || item.kind === 'review' ? item.where : item.project.name}</span>
			<time dateTime={item.at.toISOString()} title={item.at.toLocaleString()} className='tabular-nums'>
				{timeAgo(item.at, now)}
			</time>
		</span>
	</>
)

const ReviewRow = ({ item, now, unread, onOpen, command }: RowProps & { readonly command: string }) => {
	const { copied, copy } = useCopy()

	return (
		<button
			type='button'
			onClick={() => {
				void copy(command)
				onOpen()
			}}
			data-row
			className={`${ROW} w-full text-left`}
		>
			<Detail item={item} now={now} unread={unread} />
			<span className='text-dimmer text-xs' aria-live='polite'>
				{copied ? 'Copied the command' : 'Click to copy the command'}
			</span>
		</button>
	)
}

const Row = ({ item, now, unread, onOpen }: RowProps) => {
	if (item.kind === 'review') {
		return <ReviewRow item={item} now={now} unread={unread} onOpen={onOpen} command={item.command} />
	}

	if (item.kind === 'run') {
		return (
			<Link to='/checks/$run' params={{ run: item.run }} onClick={onOpen} data-row className={ROW}>
				<Detail item={item} now={now} unread={unread} />
			</Link>
		)
	}

	const { client, domain, slug } = item.project

	if (item.kind === 'interview') {
		return (
			<Link
				to='/$client/$domain/$slug/interview/$ticket'
				params={{ client, domain, slug, ticket: item.ticket }}
				onClick={onOpen}
				data-row
				className={ROW}
			>
				<Detail item={item} now={now} unread={unread} />
			</Link>
		)
	}

	if (item.kind === 'handoff') {
		return (
			<Link
				to='/$client/$domain/$slug/tickets/$ticket'
				params={{ client, domain, slug, ticket: item.ticket }}
				onClick={onOpen}
				data-row
				className={ROW}
			>
				<Detail item={item} now={now} unread={unread} />
			</Link>
		)
	}

	return (
		<Link to='/$client/$domain/$slug/feedback' params={{ client, domain, slug }} onClick={onOpen} data-row className={ROW}>
			<Detail item={item} now={now} unread={unread} />
		</Link>
	)
}

const Feed = ({ feed }: { readonly feed: NeedsYouFeed }) => {
	const { state } = feed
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
							<Row item={item} now={now} unread={feed.isUnread(item)} onOpen={() => feed.open(item)} />
						</li>
					))}
				</ul>
			)}
		</div>
	)
}

const Connected = () => {
	const feed = useNeedsYouFeed()
	return feed ? <Feed feed={feed} /> : null
}

const NeedsYou = () => {
	const feed = useNeedsYouFeed()
	if (feed) return <Feed feed={feed} />

	return (
		<NeedsYouProvider>
			<Connected />
		</NeedsYouProvider>
	)
}

export { NeedsYou }
