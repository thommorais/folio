import type { RootContent } from 'mdast'

const nodeText = (node: RootContent): string => {
	if (node.type === 'text' || node.type === 'inlineCode') return node.value
	if ('children' in node) return node.children.map(child => nodeText(child as RootContent)).join('')
	return ''
}

const headingId = (text: string): string =>
	text
		.trim()
		.toLowerCase()
		.replace(/[^\p{L}\p{N}\s-]/gu, '')
		.replace(/\s+/g, '-')
		.replace(/^-+|-+$/g, '')

export { headingId, nodeText }
