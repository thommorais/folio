import { useEntries } from '_/app/use-entries'
import { LoadError } from '_/components/load-error'
import { Markdown } from '_/components/markdown'
import { ENTRY_KIND } from '_/core/domain/entry'
import { Status } from '_/lib/async-status'

type Props = {
	readonly project: string
	readonly issueId?: string
	readonly planId?: string
	readonly uncycled?: boolean
}

export const WorkLog = ({ project, issueId, planId, uncycled = false }: Props) => {
	const logs = useEntries(project, { kind: ENTRY_KIND.LOG, issueId, planId })

	if (logs.status === Status.Failed) {
		return (
			<section className='space-y-2'>
				<h2 className='text-base font-medium'>Work log</h2>
				<LoadError message={logs.message} />
			</section>
		)
	}

	if (logs.status !== Status.Ready) return null

	const shown = uncycled ? logs.entries.filter(entry => entry.cycleId === undefined) : logs.entries

	if (shown.length === 0) return null

	return (
		<section className='space-y-2'>
			<h2 className='text-base font-medium'>Work log</h2>

			<ul className='border-border divide-border divide-y border'>
				{shown.map(entry => (
					<li key={entry.id} className='space-y-1 px-4 py-3'>
						<Markdown>{entry.body}</Markdown>
						<p className='text-dimmer text-xs'>{entry.createdAt.toLocaleString()}</p>
					</li>
				))}
			</ul>
		</section>
	)
}
