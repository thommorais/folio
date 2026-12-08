import { describe, expect, it } from 'vitest'
import { click, heading, linkTo, mountApp, named, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const body = () => text(document.querySelector('main'))
const wait = async () => {
	await new Promise(resolve => setTimeout(resolve, 200))
	await settle()
}

describe('Search page', () => {
	it('runs the query from the URL and groups the results', async () => {
		await mountApp('/search?q=architecture')
		await wait()

		expect(heading()).toBe('Search')
		expect(body()).toContain('Docs')
		expect(body()).toContain('Architecture')
	})

	it('opens a result', async () => {
		const { history } = await mountApp('/search?q=architecture')
		await wait()

		await click(linkTo('/projects/folio/docs/architecture'))

		expect(history.get()).toBe('/projects/folio/docs/architecture')
	})

	it('filters by kind', async () => {
		await mountApp('/search?q=architecture')
		await wait()

		await click(named('Tickets'))
		await wait()

		expect(body()).toContain('No results match that search.')
		expect(body()).not.toContain('Architecture')
	})

	it('searches as the query changes', async () => {
		const { history } = await mountApp('/search')

		expect(body()).toContain('Search the workspace')
		await type(document.querySelector<HTMLInputElement>('input[type="search"]'), 'repository')
		await wait()

		expect(body()).toContain('Search repository landed, benchmarks pending')
		expect(history.get()).toContain('q=repository')
	})
})
