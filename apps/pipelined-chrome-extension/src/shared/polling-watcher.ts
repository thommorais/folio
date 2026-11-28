import type { SyncSnapshot } from '@thom/pipelined-ui'

// EventSource in the page is also subject to its CSP. Poll through the same
// background transport, scheduling the next load only after this one settles.
export const createPollingWatcher = (
	load: (page: string) => Promise<SyncSnapshot>,
	onSnapshot: (snapshot: SyncSnapshot) => void,
	intervalMs = 5_000,
) => {
	let generation = 0
	let timer: ReturnType<typeof setTimeout> | undefined
	const stop = () => {
		generation++
		clearTimeout(timer)
	}
	return {
		unwatch: async () => stop(),
		watch: async (page: string) => {
			stop()
			const current = generation
			const poll = async () => {
				try {
					const snapshot = await load(page)
					if (current === generation) onSnapshot(snapshot)
				} catch {
					// Keep the current view during a temporary network failure and retry.
				} finally {
					if (current === generation) timer = setTimeout(() => void poll(), intervalMs)
				}
			}
			timer = setTimeout(() => void poll(), intervalMs)
		},
	}
}
