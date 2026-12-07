import { render } from '@solidjs/web'
import { flush } from 'solid-js'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { Markdown } from './markdown'

let dispose: (() => void) | undefined
let diagnostics: unknown[] = []

afterEach(() => {
	dispose?.()
	dispose = undefined
	document.body.innerHTML = ''
	const logged = diagnostics
	diagnostics = []
	expect(logged).toEqual([])
})

const mount = (source: string) => {
	vi.spyOn(console, 'error').mockImplementation((...args) => diagnostics.push(args))
	vi.spyOn(console, 'warn').mockImplementation((...args) => diagnostics.push(args))
	dispose = render(() => <Markdown source={source} />, document.body)
	flush()
	return document.body.firstElementChild
}

const tags = (root: Element | null | undefined) => [...(root?.children ?? [])].map(element => element.tagName)

describe('Markdown', () => {
	it('renders blocks under the page headings', () => {
		const root = mount('# Goal\n\nOne line.\n\n## Steps\n\n### Detail\n\n> quoted\n\n---')

		expect(tags(root)).toEqual(['H3', 'P', 'H4', 'H5', 'BLOCKQUOTE', 'HR'])
		expect(root?.querySelector('h3')?.textContent).toBe('Goal')
	})

	it('renders inline marks and code', () => {
		const root = mount('Some *soft*, **strong**, ~~gone~~ and `code`.\n\n```ts\nconst a = 1\n```')

		expect(root?.querySelector('em')?.textContent).toBe('soft')
		expect(root?.querySelector('strong')?.textContent).toBe('strong')
		expect(root?.querySelector('del')?.textContent).toBe('gone')
		expect(root?.querySelector('p code')?.textContent).toBe('code')
		expect(root?.querySelector('pre code')?.textContent).toBe('const a = 1')
	})

	it('renders ordered, bulleted and task lists', () => {
		const root = mount('3. three\n4. four\n\n- one\n- two\n\n- [x] done\n- [ ] open')

		expect(root?.querySelector('ol')?.getAttribute('start')).toBe('3')
		expect([...(root?.querySelectorAll('ol li') ?? [])].map(item => item.textContent)).toEqual(['three', 'four'])
		const boxes = [...(root?.querySelectorAll<HTMLInputElement>('input[type="checkbox"]') ?? [])]
		expect(boxes.map(box => box.checked)).toEqual([true, false])
		expect(boxes.every(box => box.disabled)).toBe(true)
	})

	it('renders a table with a header row', () => {
		const root = mount('| Size | Children |\n| --- | --- |\n| small | 12 |\n| large | 200 |')

		expect([...(root?.querySelectorAll('th') ?? [])].map(cell => cell.textContent)).toEqual(['Size', 'Children'])
		expect([...(root?.querySelectorAll('td') ?? [])].map(cell => cell.textContent)).toEqual([
			'small',
			'12',
			'large',
			'200',
		])
	})

	it('opens web links outside the app and folio links inside it', () => {
		const root = mount('[docs](https://example.com/docs) and [ticket](folio://projects/folio/tickets/how-dense)')

		const [web, inApp] = [...(root?.querySelectorAll('a') ?? [])]
		expect(web?.getAttribute('href')).toBe('https://example.com/docs')
		expect(web?.getAttribute('target')).toBe('_blank')
		expect(web?.getAttribute('rel')).toBe('noreferrer')
		expect(inApp?.getAttribute('href')).toBe('/projects/folio/tickets/how-dense')
		expect(inApp?.hasAttribute('target')).toBe(false)
	})

	it('keeps unsafe links as plain text', () => {
		const root = mount('[click](javascript:alert(1)) [file](file:///etc/passwd)')

		expect(root?.querySelector('a')).toBeNull()
		expect(root?.textContent).toBe('click file')
	})

	it('shows raw HTML as text and never as elements', () => {
		const root = mount('<img src="x" onerror="alert(1)">\n\nText with <b>bold</b>.')

		expect(root?.querySelector('img')).toBeNull()
		expect(root?.querySelector('b')).toBeNull()
		expect(root?.textContent).toContain('<img src="x" onerror="alert(1)">')
		expect(root?.textContent).toContain('<b>bold</b>')
	})

	it('shows an image as a link to its source', () => {
		const root = mount('![graph at 200 children](https://example.com/graph.png)')

		expect(root?.querySelector('img')).toBeNull()
		expect(root?.querySelector('a')?.textContent).toBe('graph at 200 children')
	})
})
