import { deepLinkPath } from '_/app/route-paths'

type MarkdownHref = {
	readonly href: string
	readonly external: boolean
}

const EXTERNAL_PROTOCOLS = new Set(['http:', 'https:', 'mailto:'])

const markdownHref = (url: string): MarkdownHref | undefined => {
	const inApp = deepLinkPath(url)
	if (inApp) return { href: inApp, external: false }
	if (!URL.canParse(url)) return undefined
	const parsed = new URL(url)
	return EXTERNAL_PROTOCOLS.has(parsed.protocol) ? { href: parsed.href, external: true } : undefined
}

export { markdownHref }
export type { MarkdownHref }
