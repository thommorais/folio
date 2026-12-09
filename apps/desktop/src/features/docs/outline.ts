import { headingId } from '_/components/markdown/heading'

type OutlineEntry = {
	readonly depth: number
	readonly text: string
	readonly id: string
}

const outlineOf = (source: string): readonly OutlineEntry[] => {
	const entries: OutlineEntry[] = []
	let fenced = false

	for (const line of source.split('\n')) {
		if (/^\s*(```|~~~)/.test(line)) {
			fenced = !fenced
			continue
		}
		if (fenced) continue
		const match = /^(#{1,3})\s+(.+?)\s*#*\s*$/.exec(line)
		const marker = match?.[1]
		const raw = match?.[2]
		if (!marker || !raw) continue
		const text = raw.replace(/[*_`]/g, '').trim()
		if (text === '') continue
		entries.push({ depth: marker.length, text, id: headingId(text) })
	}

	return entries
}

export { outlineOf }
export type { OutlineEntry }
