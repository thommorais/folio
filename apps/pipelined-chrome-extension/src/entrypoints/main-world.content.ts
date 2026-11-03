import type { SyncSnapshot } from '@thom/pipelined-ui'
import PocketBase from 'pocketbase'
import { defineContentScript } from 'wxt/utils/define-content-script'
import { POCKETBASE_URL } from '../shared/config'
import { extensionFetch } from '../shared/extension-fetch'
import { createPageObserver } from '../shared/page-observer'
import { createPollingWatcher } from '../shared/polling-watcher'

// Lit registers its custom element in the page's main world.
export default defineContentScript({
	matches: ['http://*/*', 'https://*/*'],
	runAt: 'document_idle',
	world: 'MAIN',
	async main() {
		// Keep custom-element registration out of WXT's build-time entrypoint loading.
		const {
			createLocationPageAdapter,
			createPocketBaseAuthAdapter,
			createPocketBaseDirectoryAdapter,
			createFolioSyncAdapter,
		} = await import('@thom/pipelined-ui')

		const HOST_ID = 'pipelined-extension-host'
		const STORAGE_KEY_ATTR = 'data-pipelined-storage-key'

		type WidgetElement = HTMLElement & {
			auth?: unknown
			sync?: unknown
			directory?: unknown
			applySnapshot?: (snapshot: SyncSnapshot) => void
		}

		// One client for both adapters: the sync writes have to carry the token the
		// auth adapter puts in this same authStore.
		const client = new PocketBase(POCKETBASE_URL)
		client.beforeSend = (url, options) => ({ url, options: { ...options, fetch: extensionFetch } })

		const auth = createPocketBaseAuthAdapter({ baseUrl: POCKETBASE_URL, client })

		// Resolves author ids to names; without it every teammate reads "Unknown".
		const directory = createPocketBaseDirectoryAdapter({ client, path: '/api/folio/feedback/members' })

		const pages = createLocationPageAdapter()
		let disposeWidget: (() => void) | undefined

		const mount = () => {
			const existing = document.getElementById(HOST_ID)
			if (existing) return

			disposeWidget?.()
			let active = true
			const page = pages.current()
			const host = document.createElement('pipelined-widget') as WidgetElement
			const adapter = createFolioSyncAdapter({ baseUrl: POCKETBASE_URL, client })
			const watcher = createPollingWatcher(adapter.load, snapshot => {
				if (active && pages.current() === page) host.applySnapshot?.(snapshot)
			})
			const sync = {
				...adapter,
				unwatch: watcher.unwatch,
				watch: async (requestedPage: string) => {
					if (active && pages.current() === page) await watcher.watch(requestedPage)
				},
			}
			disposeWidget = () => {
				active = false
				void watcher.unwatch()
			}
			host.id = HOST_ID
			host.setAttribute('storage-key', document.documentElement.getAttribute(STORAGE_KEY_ATTR) ?? 'pipelined-feedback')
			host.setAttribute('position', 'bottom-right')
			// Both are properties rather than attributes, so they are assigned directly.
			host.auth = auth
			host.sync = sync
			host.directory = directory
			document.body.appendChild(host)

			// The widget starts watching once a session exists; a subscription before
			// then would be unauthorized and see nothing.
		}

		const unmount = () => {
			observer.disconnect()
			document.getElementById(HOST_ID)?.remove()
			disposeWidget?.()
			disposeWidget = undefined
			pageObserver.detach()
		}

		// The host page's framework (React et al.) re-renders <body> and drops anything
		// it does not own, so re-attach whenever the node goes missing.
		const observer = new MutationObserver(() => {
			if (document.documentElement.hasAttribute('data-pipelined-enabled')) mount()
		})

		const start = () => {
			if (!document.documentElement.hasAttribute('data-pipelined-enabled')) return

			if (!document.body) {
				document.addEventListener('DOMContentLoaded', start, { once: true })
				return
			}

			pageObserver.attach()
			observer.observe(document.body, { childList: true, subtree: false })
			mount()
		}

		const pageObserver = createPageObserver(pages.current, () => {
			unmount()
			start()
		})

		// The isolated-world script toggles these attributes; mirror them here.
		const attributeObserver = new MutationObserver(() => {
			if (document.documentElement.hasAttribute('data-pipelined-enabled')) start()
			else unmount()
		})

		attributeObserver.observe(document.documentElement, {
			attributes: true,
			attributeFilter: ['data-pipelined-enabled', STORAGE_KEY_ATTR],
		})

		if (document.documentElement.hasAttribute('data-pipelined-enabled')) start()
	},
})
