import type { LinksPort } from '@thom/desktop-core/ports/links'

type DeepLinkApi = {
	readonly getCurrent: () => Promise<string[] | null>
	readonly onOpenUrl: (handler: (urls: string[]) => void) => Promise<() => void>
}

const createTauriLinks = (api: DeepLinkApi): LinksPort => ({
	onOpen: handler => {
		let stopped = false
		let unlisten: (() => void) | undefined
		const each = (urls: readonly string[] | null) => {
			if (stopped || !urls) return
			for (const url of urls) handler(url)
		}

		void api.getCurrent().then(each)
		void api.onOpenUrl(each).then(stop => {
			if (stopped) stop()
			else unlisten = stop
		})

		return () => {
			stopped = true
			unlisten?.()
		}
	},
})

export { createTauriLinks }
export type { DeepLinkApi }
