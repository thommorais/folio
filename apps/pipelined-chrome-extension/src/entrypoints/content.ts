import { browser } from 'wxt/browser'
import { defineContentScript } from 'wxt/utils/define-content-script'
import { isBackendRequest, NETWORK_CHANNEL } from '../shared/backend-request'
import { isEnabled } from '../shared/enabled-origins'
import { ENABLED_STORAGE_KEY, storageKeyForOrigin } from '../shared/storage-keys'

// Bridge extension storage to the main-world widget through DOM attributes.
export default defineContentScript({
	matches: ['http://*/*', 'https://*/*'],
	runAt: 'document_start',
	main(ctx) {
		ctx.addEventListener(window, 'message', event => {
			if (event.source !== window || event.origin !== location.origin) return
			const message = event.data
			if (
				message?.channel !== NETWORK_CHANNEL ||
				message?.direction !== 'request' ||
				typeof message?.id !== 'string' ||
				!isBackendRequest(message.request)
			)
				return

			const relay = async () => {
				try {
					if (!(await isEnabled(location.origin))) throw new Error('Widget disabled')
					return await browser.runtime.sendMessage({ channel: NETWORK_CHANNEL, request: message.request })
				} catch {
					return { ok: false, error: 'The extension could not contact the backend. Reload the page.' }
				}
			}
			void relay().then(response => {
				if (ctx.isValid)
					window.postMessage(
						{ channel: NETWORK_CHANNEL, direction: 'response', id: message.id, response },
						location.origin,
					)
			})
		})

		const sync = async () => {
			const enabled = await isEnabled(location.origin)
			const root = document.documentElement
			if (ctx.isInvalid || !root) return

			root.setAttribute('data-pipelined-storage-key', storageKeyForOrigin(location.origin))
			root.toggleAttribute('data-pipelined-enabled', enabled)
		}

		const onStorageChanged: Parameters<typeof browser.storage.onChanged.addListener>[0] = (changes, area) => {
			if (area === 'local' && ENABLED_STORAGE_KEY in changes) void sync()
		}

		browser.storage.onChanged.addListener(onStorageChanged)
		ctx.onInvalidated(() => {
			browser.storage.onChanged.removeListener(onStorageChanged)
			document.documentElement?.removeAttribute('data-pipelined-enabled')
		})

		ctx.addEventListener(document, 'DOMContentLoaded', () => void sync(), { once: true })
		void sync()
	},
})
