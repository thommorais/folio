import { createFileRoute } from '@tanstack/react-router'
import { NeedsYou } from '@thom/folio-ui/pages/needs-you'

export const Route = createFileRoute('/_authenticated/needs-you/')({
	component: () => (
		<div className='mx-auto w-full max-w-5xl'>
			<NeedsYou />
		</div>
	),
})
