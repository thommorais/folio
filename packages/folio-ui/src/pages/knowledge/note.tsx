import { Link, useParams } from '@tanstack/react-router'
import { Tag } from '@thom/folio-ui/components/issue/tag'
import { Heading } from '@thom/folio-ui/components/ui/heading'
import { Status } from '@thom/folio-domain/lib/async-status'
import { Markdown } from '@thom/folio-ui/components/markdown'
import { RecordGone } from '@thom/folio-ui/components/record/record-gone'
import { useKnowledge } from '@thom/folio-ui/app/use-knowledge'
import { LoadError } from '@thom/folio-ui/components/load-error'

const formatDate = (date: Date): string =>
	date.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })

const KnowledgeNote = () => {
	const { note: ref } = useParams({ from: '/_authenticated/knowledge/$note' })
	const state = useKnowledge(ref)

	if (state.status === Status.Idle || state.status === Status.Loading) return null
	if (state.status === Status.Failed) return <LoadError message={state.message} />
	if (state.status === Status.Gone) {
		return (
			<RecordGone title={state.title}>
				<Link to='/knowledge' className='text-sm underline'>
					Back to knowledge
				</Link>
			</RecordGone>
		)
	}

	const { note } = state

	return (
		<article className='space-y-8'>
			<header className='space-y-3'>
				<Link to='/knowledge' className='text-dimmer hover:text-foreground text-xs transition-colors'>
					← Knowledge
				</Link>

				<Heading>{note.title}</Heading>

				<div className='text-dimmer flex flex-wrap items-center gap-3 text-xs'>
					<span className='font-mono'>{note.slug}</span>
					<span>{formatDate(note.updatedAt)}</span>
					{note.tags.map(tag => (
						<Tag key={tag} tag={tag} />
					))}
				</div>
			</header>

			{note.body ? <Markdown>{note.body}</Markdown> : <p className='text-dim text-sm'>This note has no body.</p>}
		</article>
	)
}

export { KnowledgeNote }
