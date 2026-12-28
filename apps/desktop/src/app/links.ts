const appPath = (anchor: HTMLAnchorElement): string | undefined => {
	if (!anchor.hasAttribute('href') || anchor.target || anchor.hasAttribute('download')) return undefined
	if (anchor.relList.contains('external')) return undefined
	const url = new URL(anchor.href, document.baseURI)
	if (url.protocol !== window.location.protocol || url.host !== window.location.host) return undefined
	return url.pathname + url.search + url.hash
}

const installLinkHandler = (navigate: (path: string) => void): (() => void) => {
	const onClick = (event: MouseEvent) => {
		if (event.defaultPrevented || event.button !== 0) return
		if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
		const anchor = event.composedPath().find(item => item instanceof HTMLAnchorElement)
		const path = anchor && appPath(anchor)
		if (path === undefined) return
		event.preventDefault()
		navigate(path)
	}
	document.addEventListener('click', onClick)
	return () => document.removeEventListener('click', onClick)
}

export { installLinkHandler }
