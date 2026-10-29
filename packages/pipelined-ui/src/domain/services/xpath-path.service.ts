export type XPathPathService = {
	candidates: (xpath: string) => ReadonlyArray<string>
	depthOf: (xpath: string) => number
}

const ID_PREFIX = '//*'

const split = (xpath: string): { readonly root: string; readonly segments: ReadonlyArray<string> } => {
	if (xpath.startsWith(ID_PREFIX)) {
		const [predicate, ...rest] = xpath.slice(ID_PREFIX.length).split('/')
		return { root: `${ID_PREFIX}${predicate}`, segments: rest.filter(Boolean) }
	}

	const segments = xpath.split('/').filter(Boolean)
	return { root: '', segments }
}

const join = (root: string, segments: ReadonlyArray<string>): string =>
	root ? [root, ...segments].join('/') : `/${segments.join('/')}`

/**
 * Progressively shorter forms of `xpath`, deepest first. Resolving against this
 * list lets a pin fall back to the nearest surviving ancestor when its exact
 * element is gone, instead of orphaning outright.
 */
export const createXPathPathService = (): XPathPathService => ({
	candidates: (xpath: string): ReadonlyArray<string> => {
		const { root, segments } = split(xpath)

		if (segments.length === 0) return [xpath]

		const paths: string[] = []
		for (let length = segments.length; length > 0; length -= 1) {
			paths.push(join(root, segments.slice(0, length)))
		}

		if (root) paths.push(root)

		return paths
	},

	depthOf: (xpath: string): number => {
		const { root, segments } = split(xpath)
		return segments.length + (root ? 1 : 0)
	},
})
