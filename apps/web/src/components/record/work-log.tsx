import { useEntries } from '_/app/use-entries'
import { LoadError } from '_/components/load-error'
import { Markdown } from '_/components/markdown'
import { ENTRY_KIND } from '_/core/domain/entry'
import { Status } from '_/lib/async-status'
import { useProjectRef } from '_/routing/use-project-ref'

type Props = {
	readonly project: string
	readonly issueId?: string
	readonly planId?: string
}

const WorkLog = ({ project, issueId, planId }: Props) => {
	const logs = useEntries(useProjectRef(project), { kind: ENTRY_KIND.LOG, issueId, planId })

	if (logs.status === Status.Failed) {
		return (
			<section className='space-y-2'>
				<h2 className='text-base font-medium'>Work log</h2>
				<LoadError message={logs.message} />
			</section>
		)
	}

	if (logs.status !== Status.Ready) return null

	if (logs.entries.length === 0) return null

	return (
		<section className='space-y-2'>
			<h2 className='text-base font-medium'>Work log</h2>

			<ul className='border-border divide-border divide-y border'>
				{logs.entries.map(entry => (
					<li key={entry.id} className='space-y-1 px-4 py-3'>
						<Markdown>{entry.body}</Markdown>
						<p className='text-dimmer text-xs'>{entry.createdAt.toLocaleString()}</p>
					</li>
				))}
			</ul>
		</section>
	)
}

export { WorkLog }
