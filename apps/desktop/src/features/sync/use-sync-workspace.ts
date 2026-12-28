import { toast } from '@journ/bloom-solid/toast'
import { createSignal } from 'solid-js'
import { useIntlayer } from 'solid-intlayer'
import { useContainer } from '_/app/container'
import { refreshData } from '_/app/refresh'
import { useShell } from '_/components/shell/shell-context'

const TOAST_ID = 'workspace-sync'

const useSyncWorkspace = () => {
	const content = useIntlayer('search')
	const { sync } = useContainer()
	const shell = useShell()
	const [pending, setPending] = createSignal(false)

	return async () => {
		if (pending()) return
		setPending(true)
		toast.loading(content.syncing.value, { id: TOAST_ID })
		const result = await sync.auto(`sync: ${new Date().toISOString()}`)
		setPending(false)
		if (!result.success) {
			toast.error(content.syncFailed.value, { id: TOAST_ID, description: content.syncFailedDetail.value })
			return
		}
		toast.success(content.synced.value, { id: TOAST_ID, description: result.data.message })
		refreshData()
		shell.inbox.refresh()
	}
}

export { useSyncWorkspace }
