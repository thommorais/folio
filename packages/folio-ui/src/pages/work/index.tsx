import { useParams } from '@tanstack/react-router'
import { useScope } from '@thom/folio-ui/routing/use-scope'
import { Handoffs } from './handoffs'
import { LastLog } from './last-log'
import { NeedsInput } from './needs-input'
import { Summary } from './summary'

const Work = () => {
	const { slug } = useParams({ from: '/_authenticated/$client/$domain/$slug/work' })
	const { client, domain } = useScope()

	const scope = { client, domain, slug }

	return (
		<div className='space-y-4'>
			<Summary slug={slug} />

			<NeedsInput scope={scope} />

			<LastLog scope={scope} />

			<Handoffs scope={scope} />
		</div>
	)
}

export { Work }
