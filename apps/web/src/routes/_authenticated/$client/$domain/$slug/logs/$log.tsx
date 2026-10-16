import { createFileRoute } from '@tanstack/react-router'
import { LogDetail } from '_/pages/log'

export const Route = createFileRoute('/_authenticated/$client/$domain/$slug/logs/$log')({
	component: LogDetail,
})
