import { createFileRoute } from '@tanstack/react-router'
import { Decisions } from '@thom/folio-ui/pages/decisions'

export const Route = createFileRoute('/_authenticated/$client/$domain/$slug/decisions/$number')({
	component: Decisions,
})
