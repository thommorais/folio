import { useEntries } from '@thom/folio-ui/app/use-entries'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { ENTRY_KIND } from '@thom/folio-domain/core/domain/entry'
import type { Issue } from '@thom/folio-domain/core/domain/issue'
import { Status } from '@thom/folio-domain/lib/async-status'
import { useProjectRef } from '@thom/folio-ui/routing/use-project-ref'

type Props = {
	readonly project: string
	readonly ticket: Issue
}

const Answer = ({ project, ticket }: Props) => {
	const details = useEntries(useProjectRef(project), { kind: ENTRY_KIND.RESOLUTION, issueId: ticket.id })
	const detail =
		details.status === Status.Ready ? details.entries.find(entry => entry.id === ticket.resolutionEntry) : undefined

	return (
		<section className='border-border border px-4 py-3'>
			<h2 className='text-dim mb-2 text-xs'>Answer</h2>
			<p className='text-base font-medium'>{ticket.resolution}</p>
			{detail?.body && (
				<div className='border-border mt-3 border-t pt-3 text-sm'>
					<Markdown>{detail.body}</Markdown>
				</div>
			)}
		</section>
	)
}

export { Answer }
