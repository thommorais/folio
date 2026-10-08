import { Check, Copy } from 'lucide-react'
import { Link } from '@tanstack/react-router'
import { Button } from '@thom/ui/button'
import { toast } from '@thom/ui/toast'
import { useCopy } from '_/app/use-copy'
import { useEntries } from '_/app/use-entries'
import { useIssues } from '_/app/use-issues'
import { LoadError } from '_/components/load-error'
import { MarkdownPreview } from '_/components/markdown/preview'
import { ENTRY_KIND, type Entry } from '_/core/domain/entry'
import { isTerminal, type Issue } from '_/core/domain/issue'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'

type Scope = {
	readonly client: string
	readonly domain: string
	readonly slug: string
}

const resumeCommand = (entry: Entry): string => `folio resume ${entry.issueId}`

const CopyResume = ({ command }: { readonly command: string }) => {
	const { copied, copy } = useCopy()

	return (
		<Button
			variant='outline'
			size='sm'
			aria-label={`Copy ${command}`}
			onClick={() => {
				copy(command).catch(() => toast.error('Could not copy the command.'))
			}}
		>
			{copied ? <Check data-slot='icon' /> : <Copy data-slot='icon' />}
			{copied ? 'Copied' : 'Copy resume'}
		</Button>
	)
}

const Handoff = ({
	scope,
	entry,
	ticket,
}: {
	readonly scope: Scope
	readonly entry: Entry
	readonly ticket: Issue | undefined
}) => (
	<li className='flex items-start gap-4 px-4 py-3'>
		<div className='min-w-0 flex-1 space-y-1'>
			<MarkdownPreview className='line-clamp-3 text-sm'>{entry.body}</MarkdownPreview>
			<p className='text-dimmer flex flex-wrap gap-x-2 text-xs'>
				<span>{entry.createdAt.toLocaleString()}</span>
				{ticket !== undefined && (
					<>
						<span aria-hidden>·</span>
						<Link
							to='/$client/$domain/$slug/tickets/$ticket'
							params={{ ...scope, ticket: ticket.slug }}
							className='hover:text-foreground transition-colors'
						>
							{ticket.title}
						</Link>
					</>
				)}
				{entry.branch !== '' && (
					<>
						<span aria-hidden>·</span>
						<span className='font-mono'>{entry.branch}</span>
					</>
				)}
			</p>
		</div>
		<CopyResume command={resumeCommand(entry)} />
	</li>
)

const Handoffs = ({ scope }: { readonly scope: Scope }) => {
	const handoffs = useEntries(useProjectRef(scope.slug), { kind: ENTRY_KIND.HANDOFF })
	const issues = useIssues(useProjectRef(scope.slug))

	if (handoffs.status === Status.Failed) return <LoadError message={handoffs.message} />
	if (handoffs.status !== Status.Ready) return null

	const tickets = issues.status === Status.Ready ? issues.issues : []
	const live = handoffs.entries.filter(entry => {
		const ticket = tickets.find(issue => issue.id === entry.issueId)
		return ticket === undefined || !isTerminal(ticket.status)
	})
	if (live.length === 0) return null

	return (
		<section className='space-y-2'>
			<header className='flex items-baseline gap-2'>
				<span className='text-dim text-xs tracking-widest uppercase'>Handoffs</span>
				<span className='text-dimmer text-xs tabular-nums'>{live.length}</span>
			</header>
			<ul className='border-border divide-border divide-y border'>
				{live.map(entry => (
					<Handoff
						key={entry.id}
						scope={scope}
						entry={entry}
						ticket={tickets.find(issue => issue.id === entry.issueId)}
					/>
				))}
			</ul>
		</section>
	)
}

export { Handoffs }
