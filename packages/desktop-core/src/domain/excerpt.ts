const FENCE = /^\s*(```|~~~)/
const HEADING = /^\s*#{1,6}\s/
const SKIPPED = /^\s*(\||([-*_])\s*(\2\s*){2,}$)/

const plain = (line: string): string =>
	line
		.replace(/^\s*(#{1,6}|>|[-*+]|\d+[.)])\s+/, '')
		.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
		.replace(/\*\*|`/g, '')
		.trim()

const excerptOf = (title: string, body: string): string => {
	const heading = plain(title)
	const found: string[] = []
	let fenced = false
	for (const line of body.split('\n')) {
		if (FENCE.test(line)) {
			fenced = !fenced
			if (found.length > 0) break
			continue
		}
		if (fenced) continue
		const text = plain(line)
		if (text === '' || HEADING.test(line) || SKIPPED.test(line)) {
			if (found.length > 0) break
			continue
		}
		if (found.length === 0 && text === heading) continue
		found.push(text)
	}
	return found.join(' ')
}

export { excerptOf }
