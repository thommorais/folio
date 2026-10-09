import { createFileRoute } from '@tanstack/react-router'
import { Work } from '_/pages/work'

export const Route = createFileRoute('/_authenticated/$client/$domain/$slug/work')({
	component: Work,
})
