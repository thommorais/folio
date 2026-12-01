import { noteAge } from '@thom/folio-domain/core/domain/note-age'
import { cn } from '@thom/libs/cn'
import { StickyNote } from 'lucide-react'

type Props = {
	readonly note: string
	readonly at: Date | undefined
	readonly now?: Date
	readonly className?: string
}

const TicketNote = ({ note, at, now = new Date(), className }: Props) => (
	<p className={cn('text-dim flex min-w-0 items-center gap-1.5 text-xs', className)}>
		<StickyNote aria-hidden size={12} className='shrink-0' />
		<span className='sr-only'>Note:</span>
		<span className='truncate'>{note}</span>
		{at && (
			<time
				dateTime={at.toISOString()}
				title={at.toLocaleString()}
				className='text-dimmer shrink-0 tabular-nums'
			>
				· {noteAge(at, now)}
			</time>
		)}
	</p>
)

export { TicketNote }
