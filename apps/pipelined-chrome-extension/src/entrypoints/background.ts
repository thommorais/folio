import { browser } from 'wxt/browser'
import { defineBackground } from 'wxt/utils/define-background'
import { createBackendRequestHandler, NETWORK_CHANNEL } from '../shared/backend-request'
import { POCKETBASE_URL } from '../shared/config'

export default defineBackground(() => {
	const handle = createBackendRequestHandler(POCKETBASE_URL)
	browser.runtime.onMessage.addListener((message, sender, sendResponse) => {
		if (sender.id !== browser.runtime.id || message?.channel !== NETWORK_CHANNEL) return
		void handle(message.request).then(sendResponse)
		return true
	})
})
