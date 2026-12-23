import { describe, expect, it } from 'vitest'
import { click, linkTo, mountApp, named, text, useAppTests } from '_/test/render-app'

useAppTests()

const row = (title: string) =>
	[...document.querySelectorAll('main li')].find(item => text(item.querySelector('a')).startsWith(title))
const times = (value: string, part: string) => value.split(part).length - 1

describe('excerpts', () => {
	it('shows the text of a doc under its title', async () => {
		await mountApp('/projects/folio/docs')

		expect(text(row('Architecture')?.querySelector('p'))).toMatch(/^Hexagonal\. The domain has no dependencies/)
	})

	it('shows no excerpt for a journal entry that has only a title', async () => {
		await mountApp('/projects/folio/journal')
		const entry = row('Search repository landed, benchmarks pending')

		expect(entry).toBeDefined()
		expect(entry?.querySelector('p')).toBeNull()
	})

	it('does not repeat the title in a search result', async () => {
		await mountApp('/search?q=permissions')
		await expect.poll(() => row('Permissions')).toBeDefined()

		expect(text(row('Permissions')?.querySelector('p'))).toMatch(/^Every project has members/)
		expect(times(text(row('Permissions')), 'Permissions')).toBe(1)
	})
})

describe('decision header', () => {
	it('keeps the title apart from the actions', async () => {
		await mountApp('/projects/folio/decisions/2')
		const title = [...document.querySelectorAll('main h2')].find(
			item => text(item) === 'Search ranks titles over bodies',
		)

		expect(title).toBeDefined()
		expect(named('Accept')).toBeDefined()
		expect(title?.parentElement?.contains(named('Accept')!)).toBe(true)
		expect(named('Accept')?.parentElement?.contains(title!)).toBe(false)
	})
})

describe('ticket side column', () => {
	it('opens over the ticket and closes again', async () => {
		await mountApp('/projects/folio/tickets/prototype-the-rail')
		const column = () => document.querySelector('main aside')?.parentElement
		const closed = column()?.className

		await click(named('Toggle context'))
		expect(column()?.className).toContain('absolute')

		await click(named('Toggle context'))
		expect(column()?.className).toBe(closed)
	})

	it('gives the full parent title when it is cut', async () => {
		await mountApp('/projects/folio/tickets/prototype-the-rail')

		const parent = linkTo('/projects/folio/tickets/plan-the-graph-view', document.querySelector('main nav')!)
		expect(parent?.title).toBe('Plan the graph view')
	})
})
