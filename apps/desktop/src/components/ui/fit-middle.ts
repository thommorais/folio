const ELLIPSIS = '…'

const fitMiddle = (text: string, width: number, measure: (value: string) => number): string => {
	if (measure(text) <= width) return text
	const characters = Array.from(text)
	const cut = (kept: number) => {
		const head = characters.slice(0, Math.ceil(kept / 2)).join('')
		const tail = characters.slice(characters.length - Math.floor(kept / 2)).join('')
		return `${head.trimEnd()}${ELLIPSIS}${tail.trimStart()}`
	}
	let low = 0
	let high = characters.length - 1
	while (low < high) {
		const middle = Math.ceil((low + high) / 2)
		if (measure(cut(middle)) <= width) low = middle
		else high = middle - 1
	}
	return cut(low)
}

export { fitMiddle }
