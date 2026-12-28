import * as ticketDomain from '@thom/desktop-core/domain/ticket'
import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureTickets, DEMO_TICKETS } from '@thom/adapter-desktop-fixtures/tickets'
import { EntriesError, type EntriesPort } from '@thom/desktop-core/ports/entries'
import { TicketsError, type TicketsPort } from '@thom/desktop-core/ports/tickets'
import { err } from '@thom/safe-return'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { alert, click, linkTo, mountApp, named, press, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const writeText = vi.fn(async (_value: string) => undefined)

beforeEach(() => {
	Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true })
})

afterEach(() => {
	writeText.mockClear()
})

const tickets = (slug = '') => `/projects/folio/tickets${slug ? `/${slug}` : ''}`

const treeRows = () => [...document.querySelectorAll('[role="treeitem"]')]
const treeTitles = () => treeRows().map(row => text(row.querySelector('a span')))
const treeRow = (title: string) => treeRows().find(row => text(row.querySelector('a span')) === title)
const detail = () => document.querySelector('main section[aria-label]')
const detailTitle = () => text(detail()?.querySelector('h2'))
const rail = () => document.querySelector('main aside')
const railBlock = (title: string) =>
	[...(rail()?.querySelectorAll('section') ?? [])].find(section => text(section.querySelector('h2')) === title)
const relation = (label: string) => {
	const title = [...(rail()?.querySelectorAll('h3') ?? [])].find(element => text(element) === label)
	return title ? [...(title.nextElementSibling?.querySelectorAll('a') ?? [])].map(link => text(link)) : undefined
}
const tab = (label: string) =>
	[...document.querySelectorAll<HTMLElement>('[role="tab"]')].find(element => text(element).trim().startsWith(label))

const PLAN_CHILDREN = [
	'Decide what the view shows',
	'How dense does the graph get',
	'Prototype the rail',
	'Embed a graph library',
]

describe('ticket tree', () => {
	it('lists the top-level tickets of the project and asks for a selection', async () => {
		await mountApp(tickets())

		expect(treeTitles()).toEqual(['Make the work legible', 'Search ranking ignores recency'])
		expect(text(document.querySelector('main'))).toContain('Select a ticket to read it.')
	})

	it('expands and collapses one ticket', async () => {
		await mountApp(tickets())

		await click(named('Expand: Make the work legible'))
		expect(treeRow('Make the work legible')?.getAttribute('aria-expanded')).toBe('true')
		expect(treeTitles()).toContain('Plan the graph view')
		expect(treeTitles()).not.toContain('How dense does the graph get')

		await click(named('Collapse: Make the work legible'))
		expect(treeTitles()).toEqual(['Make the work legible', 'Search ranking ignores recency'])
	})

	it('shows one, two or three active bars for each ticket priority', async () => {
		await mountApp(tickets())
		await click(named('Expand all'))

		for (const [priority, count] of [
			['low', 1],
			['medium', 2],
			['high', 3],
		] as const) {
			const glyph = document.querySelector(`[role="treeitem"] [aria-label="Priority: ${priority}"] svg`)
			expect(glyph?.getAttribute('viewBox')).toBe('0 0 16 16')
			expect(glyph?.querySelector('path:not([opacity])')?.getAttribute('d')?.match(/M/g)).toHaveLength(count)
		}
	})

	it('expands and collapses every ticket', async () => {
		await mountApp(tickets())

		await click(named('Expand all'))
		expect(treeRows()).toHaveLength(15)
		expect(treeRow('How dense does the graph get')?.getAttribute('aria-level')).toBe('3')

		await click(named('Collapse all'))
		expect(treeRows()).toHaveLength(2)
	})

	it('reveals and selects a deep-linked ticket', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		expect(treeTitles().slice(0, 6)).toEqual(['Make the work legible', 'Plan the graph view', ...PLAN_CHILDREN])
		expect(treeRow('How dense does the graph get')?.getAttribute('aria-selected')).toBe('true')
		expect(treeRow('Plan the graph view')?.getAttribute('aria-selected')).toBe('false')
	})

	it('shows archived tickets on request', async () => {
		const archived = DEMO_TICKETS.map(ticket =>
			ticket.slug === 'search-ranking-ignores-recency' ? { ...ticket, archived: true } : ticket,
		)
		const port = createFixtureTickets(archived)
		const list = vi.fn(port.list)
		await mountApp(tickets(), { tickets: { ...port, list } })

		expect(treeTitles()).toEqual(['Make the work legible'])

		await click(named('Show archived tickets'))

		expect(list).toHaveBeenLastCalledWith('folio', { includeArchived: true })
		expect(treeTitles()).toEqual(['Make the work legible', 'Search ranking ignores recency'])
		expect(named('Hide archived tickets')).toBeDefined()
	})

	it('says when the project has no tickets', async () => {
		await mountApp('/projects/welligence-web/tickets')

		expect(text(document.querySelector('[role="tree"]'))).toBe('No tickets in this project.')
	})

	it('shows a load error and loads again on retry', async () => {
		const port = createFixtureTickets()
		const list = vi
			.fn<TicketsPort['list']>()
			.mockResolvedValueOnce(err(TicketsError.Unavailable))
			.mockImplementation(port.list)
		await mountApp(tickets(), { tickets: { ...port, list } })

		expect(text(alert())).toContain('Could not load tickets. The URL is kept.')

		await click(named('Retry'))

		expect(alert()).toBeNull()
		expect(treeTitles()).toEqual(['Make the work legible', 'Search ranking ignores recency'])
	})
})

describe('ticket detail', () => {
	it('shows the ticket with its ancestry and properties', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		expect(detailTitle()).toBe('How dense does the graph get')
		const ancestry = document.querySelector('nav[aria-label="Ancestry"]')
		expect([...(ancestry?.querySelectorAll('a') ?? [])].map(link => link.getAttribute('href'))).toEqual([
			tickets('make-the-work-legible'),
			tickets('plan-the-graph-view'),
		])
		expect(text(detail())).toContain('depth 3')
		expect(text(detail())).toContain('design')
		expect(text(detail())).toContain('spike')
		expect(text(detail())).toContain('unassigned')
		expect(text(detail())).toContain('no due date')
		expect(text(detail())).toContain('A hand-rolled layout is fine for a map with a dozen children')
	})

	it('renders the description as markdown', async () => {
		const written = DEMO_TICKETS.map(ticket =>
			ticket.slug === 'prototype-the-rail'
				? { ...ticket, body: 'Build it **twice**.\n\n- first pass\n- second pass' }
				: ticket,
		)
		await mountApp(tickets('prototype-the-rail'), { tickets: createFixtureTickets(written) })

		expect(text(detail()?.querySelector('strong'))).toBe('twice')
		expect([...(detail()?.querySelectorAll('ul li') ?? [])].map(item => text(item))).toEqual([
			'first pass',
			'second pass',
		])
	})

	it('says when a ticket has no description and no status note', async () => {
		await mountApp(tickets('make-the-work-legible'))

		expect(text(detail())).toContain('No description.')
		expect(text(detail())).toContain('No status note. Say where the work stands in one line.')
		expect(text(detail())).toContain('depth 1')
	})

	it('edits the status note from the note box', async () => {
		await mountApp(tickets('make-the-work-legible'))

		await press('n')
		const input = document.querySelector<HTMLInputElement>('input[aria-label="Status note"]')
		await type(input, 'Blocked on the review')
		await press('Enter', input!)

		expect(text(detail())).toContain('Blocked on the review')
	})

	it('lists the activity of the ticket by day', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		expect(text(tab('Activity'))).toBe('Activity 2')
		await click(tab('Activity'))

		const entries = [...(detail()?.querySelectorAll('li') ?? [])].map(entry => text(entry))
		expect(text(detail()?.querySelector('h3'))).toBe('Today')
		expect(entries).toHaveLength(4)
		expect(entries[0]).toContain('13:00')
		expect(entries[0]).toContain('Real maps in this workspace top out around 12 children')
		expect(text(detail())).toContain('History')
		expect(entries[1]).toContain('11:00')
		expect(entries[1]).toContain('Generated maps at 10, 50 and 200 children.')
	})

	it('offers only the record tabs that work', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		const records = document.querySelector('[aria-label="Ticket records"]')
		expect([...(records?.querySelectorAll('[role="tab"]') ?? [])].map(element => text(element))).toEqual([
			'Overview',
			'Activity 2',
			'Children',
			'Docs',
			'Plans',
			'Decisions',
		])
	})

	it('lists the children of the ticket', async () => {
		const { history } = await mountApp(tickets('plan-the-graph-view'))

		expect(text(tab('Children'))).toBe('Children 4')
		await click(tab('Children'))

		const children = [...(detail()?.querySelectorAll('li a') ?? [])]
		expect(children.map(child => text(child))).toEqual(PLAN_CHILDREN)

		await click(linkTo(tickets('prototype-the-rail'), detail() ?? undefined))
		expect(history.get()).toBe(tickets('prototype-the-rail'))
		expect(detailTitle()).toBe('Prototype the rail')
	})

	it('shows the whole subtree and focuses it', async () => {
		const { history } = await mountApp(tickets('make-the-work-legible'))

		await click(tab('Children'))

		expect(text(detail())).toContain('Whole subtree')
		expect(detail()?.querySelectorAll('li a').length).toBeGreaterThan(9)

		await click(named('Focus subtree'))

		expect(history.get()).toContain('focus=make-the-work-legible')
	})

	it('opens another ticket on its overview', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await click(tab('Children'))
		await click(linkTo(tickets('prototype-the-rail'), detail() ?? undefined))

		expect(tab('Overview')?.getAttribute('aria-selected')).toBe('true')
		expect(tab('Children')?.getAttribute('aria-selected')).toBe('false')
		expect(text(detail())).not.toContain('No children.')

		await click(tab('Activity'))
		await click(linkTo(tickets('decide-what-the-view-shows'), rail() ?? undefined))

		expect(tab('Overview')?.getAttribute('aria-selected')).toBe('true')
	})

	it('moves to the previous and next sibling', async () => {
		const { history } = await mountApp(tickets('how-dense-does-the-graph-get'))

		await click(named('Next sibling'))
		expect(history.get()).toBe(tickets('prototype-the-rail'))
		expect(detailTitle()).toBe('Prototype the rail')

		await click(named('Previous sibling'))
		await click(named('Previous sibling'))
		expect(history.get()).toBe(tickets('decide-what-the-view-shows'))
		expect(named<HTMLButtonElement>('Previous sibling')?.disabled).toBe(true)
	})

	it('shows a deleted ticket as gone with a way back', async () => {
		await mountApp(tickets('no-such-ticket'))

		expect(text(detail() ?? document.querySelector('main'))).toContain('This ticket no longer exists')
		expect(named('Back to Tickets')?.getAttribute('href')).toBe(tickets())
		expect(rail()).toBeNull()
	})

	it('shows a load error and loads again on retry', async () => {
		const port = createFixtureEntries()
		const forTicket = vi
			.fn<EntriesPort['forTicket']>()
			.mockResolvedValueOnce(err(EntriesError.Unavailable))
			.mockImplementation(port.forTicket)
		await mountApp(tickets('how-dense-does-the-graph-get'), { entries: { ...port, forTicket } })

		expect(text(alert())).toContain('Could not load this ticket.')

		await click(named('Retry'))

		expect(alert()).toBeNull()
		expect(detailTitle()).toBe('How dense does the graph get')
	})
})

describe('subtree focus', () => {
	const focusButton = () => named<HTMLButtonElement>('Focus subtree')
	const trail = () => document.querySelector('nav[aria-label="Focused subtree"]')

	it('shows only the subtree of the ticket and leaves a trail to exit', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await click(focusButton())

		expect(focusButton()?.getAttribute('aria-pressed')).toBe('true')
		expect(treeTitles()).toEqual(['Plan the graph view', ...PLAN_CHILDREN])
		expect([...(trail()?.querySelectorAll('button') ?? [])].map(button => text(button))).toEqual([
			'All tickets',
			'Make the work legible',
		])

		await click(named('Make the work legible', trail() ?? undefined))

		expect(treeTitles()[0]).toBe('Make the work legible')
		expect(treeTitles()).not.toContain('Search ranking ignores recency')

		await click(named('All tickets', trail() ?? undefined))

		expect(trail()).toBeNull()
		expect(treeTitles()).toContain('Search ranking ignores recency')
		expect(treeTitles()).toContain('Plan the graph view')
	})

	it('exits the focus from the same button', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await click(focusButton())
		await click(focusButton())

		expect(focusButton()?.getAttribute('aria-pressed')).toBe('false')
		expect(trail()).toBeNull()
		expect(treeTitles()).toContain('Search ranking ignores recency')
	})

	it('exits the focus when a ticket outside the subtree opens', async () => {
		const { history } = await mountApp(tickets('plan-the-graph-view'))

		await click(focusButton())
		await click(named('Next sibling'))

		expect(history.get()).toBe(tickets('rank-the-graph-by-longest-path'))
		expect(trail()).toBeNull()
		expect(treeTitles()).toContain('Search ranking ignores recency')
	})

	it('keeps the focus in the URL, and Back leaves it', async () => {
		const { history } = await mountApp(tickets('plan-the-graph-view'))

		await click(focusButton())
		expect(history.get()).toBe(`${tickets('plan-the-graph-view')}?focus=plan-the-graph-view`)

		await click(named('Make the work legible', trail() ?? undefined))
		expect(history.get()).toBe(`${tickets('plan-the-graph-view')}?focus=make-the-work-legible`)

		history.back()
		history.back()
		await settle()

		expect(history.get()).toBe(tickets('plan-the-graph-view'))
		expect(trail()).toBeNull()
		expect(focusButton()?.getAttribute('aria-pressed')).toBe('false')
	})

	it('opens a focused URL with the subtree in focus', async () => {
		await mountApp(`${tickets('how-dense-does-the-graph-get')}?focus=plan-the-graph-view`)

		expect(treeTitles()).toEqual(['Plan the graph view', ...PLAN_CHILDREN])
		expect(trail()).not.toBeNull()
	})

	it('keeps the focus while moving inside the subtree', async () => {
		const { history } = await mountApp(tickets('plan-the-graph-view'))

		await click(focusButton())
		await click(treeRow('Prototype the rail')?.querySelector('a'))

		expect(history.get()).toBe(`${tickets('prototype-the-rail')}?focus=plan-the-graph-view`)
		expect(treeTitles()).toEqual(['Plan the graph view', ...PLAN_CHILDREN])

		await press('k')

		expect(history.get()).toBe(`${tickets('how-dense-does-the-graph-get')}?focus=plan-the-graph-view`)
	})

	it('offers no focus for a ticket without children', async () => {
		await mountApp(tickets('prototype-the-rail'))

		expect(focusButton()?.disabled).toBe(true)
	})
})

describe('context rail', () => {
	it('lists the siblings and marks the current ticket', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		expect(text(rail()?.querySelector('h2'))).toBe('Siblings in Plan the graph view')
		const siblings = [...(rail()?.querySelector('section ul')?.querySelectorAll('a') ?? [])]
		expect(siblings.map(link => text(link))).toEqual(PLAN_CHILDREN)
		expect(siblings.map(link => link.getAttribute('aria-current'))).toEqual([null, 'true', null, null])
	})

	it('shows seven siblings around the current ticket and counts the rest', async () => {
		await mountApp(tickets('ship-the-wayfinder-view'))

		const block = railBlock('Siblings in Make the work legible')
		expect([...(block?.querySelectorAll('a') ?? [])].map(link => text(link))).toEqual([
			'Order each rank by barycentre',
			'Give each wayfinder type its own node shape',
			"Dim everything off the hovered node's path",
			'Keep the grouped list as the fallback',
			'Draw the edges',
			'Ship the wayfinder view',
			'Make the graph keyboard navigable',
		])
		expect([...(block?.querySelectorAll('p') ?? [])].map(line => text(line))).toEqual(['+2 more'])
	})

	it('titles the siblings of a top-level ticket', async () => {
		await mountApp(tickets('make-the-work-legible'))

		expect(text(rail()?.querySelector('h2'))).toBe('Top-level tickets')
	})

	it('lists blockers, blocked tickets and related tickets', async () => {
		const linked = DEMO_TICKETS.map(ticket => {
			if (ticket.slug === 'draw-the-edges') return { ...ticket, dependsOn: ['rank-the-graph-by-longest-path'] }
			if (ticket.slug === 'ship-the-wayfinder-view') return { ...ticket, dependsOn: ['draw-the-edges'] }
			if (ticket.slug === 'prototype-the-rail') return { ...ticket, relatedTo: ['draw-the-edges'] }
			return ticket
		})
		await mountApp(tickets('draw-the-edges'), { tickets: createFixtureTickets(linked) })

		expect(relation('Depends on')).toEqual(['Rank the graph by longest path'])
		expect(relation('Blocks')).toEqual(['Ship the wayfinder view'])
		expect(relation('Related to')).toEqual(['Prototype the rail'])
		expect(text(rail())).not.toContain('No blockers, blocks nothing')
	})

	it('says when a ticket has no relations', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		expect(text(rail())).toContain('No blockers, blocks nothing')
	})

	it('offers Record the answer on a decision ticket', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		const block = railBlock('Decision ticket')
		expect(text(block?.querySelector('p'))).toBe('Closes only with an answer. Status alone cannot close it.')
		expect(named<HTMLButtonElement>('Record the answer', block)?.disabled).toBe(false)
	})

	it('records an answer and closes the decision ticket', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))
		const block = railBlock('Decision ticket')

		await click(named('Record the answer', block))
		await type(
			document.querySelector<HTMLInputElement>('textarea[aria-label="Answer"]'),
			'Stay hand-rolled up to 40 children.',
		)
		await click(named('Save answer', block))

		expect(text(railBlock('Decision ticket')?.querySelector('p'))).toContain('Stay hand-rolled up to 40 children.')
		expect(text(detail())).toContain('Done')
	})

	it('shows the answer of a resolved decision ticket', async () => {
		const resolved = DEMO_TICKETS.map(ticket =>
			ticket.slug === 'how-dense-does-the-graph-get'
				? { ...ticket, status: 'done' as const, resolution: 'Stay hand-rolled up to 40 children.' }
				: ticket,
		)
		await mountApp(tickets('how-dense-does-the-graph-get'), { tickets: createFixtureTickets(resolved) })

		const block = railBlock('Decision ticket')
		expect(text(block?.querySelector('h3'))).toBe('Answer')
		expect(text(block?.querySelector('p'))).toBe('Stay hand-rolled up to 40 children.')
		expect(named('Record the answer', block)).toBeUndefined()
	})

	it('links the interview attached to the ticket', async () => {
		const { history } = await mountApp(tickets('how-dense-does-the-graph-get'))

		const block = railBlock('Interview')
		expect(text(block)).toContain('How dense does the graph get')
		await click(linkTo('/projects/folio/interviews/how-dense', block))

		expect(history.get()).toBe('/projects/folio/interviews/how-dense')
	})

	it('has no decision block for ordinary work', async () => {
		await mountApp(tickets('make-the-work-legible'))

		expect(railBlock('Decision ticket')).toBeUndefined()
	})

	it('copies the link, the slug and the resume command', async () => {
		await mountApp(tickets('how-dense-does-the-graph-get'))

		await click(named('Link'))
		expect(writeText).toHaveBeenLastCalledWith('folio://projects/folio/tickets/how-dense-does-the-graph-get')

		await click(named('Slug how-dense-does-the-graph-get'))
		expect(writeText).toHaveBeenLastCalledWith('how-dense-does-the-graph-get')

		await click(named('Resume command'))
		expect(writeText).toHaveBeenLastCalledWith('folio resume how-dense-does-the-graph-get --project folio')
		expect(text(rail()?.querySelector('[role="status"]'))).toBe('Copied')
	})
})

describe('board view', () => {
	it('columns the tickets by status and opens a card', async () => {
		const { history } = await mountApp(`${tickets()}?view=board`)

		expect(text(document.body)).toContain('Nothing here.')
		expect(named('In progress')).toBeUndefined()

		for (const status of ['Open', 'In progress', 'Blocked', 'Pending', 'Done']) {
			expect([...document.querySelectorAll('section h2')].map(element => text(element))).toContain(status)
		}
		await click(linkTo('/projects/folio/tickets/make-the-work-legible?view=board'))

		expect(history.get()).toBe('/projects/folio/tickets/make-the-work-legible?view=board')
	})

	it('moves a card to another column with its status control', async () => {
		await mountApp(`${tickets()}?view=board`)
		const card = [...document.querySelectorAll<HTMLElement>('li[draggable="true"]')].find(element =>
			text(element).includes('Search ranking ignores recency'),
		)!
		const done = document.querySelector<HTMLElement>('section[aria-label="Done"]')!
		const select = card.querySelector<HTMLSelectElement>('select')!

		select.value = 'done'
		select.dispatchEvent(new Event('change', { bubbles: true }))
		await settle()

		expect(text(done)).toContain('Search ranking ignores recency')
	})

	it('filters the tree by text and clears', async () => {
		await mountApp(tickets())

		await click(named('Filter'))
		await type(document.querySelector<HTMLInputElement>('input[aria-label="Filter"]')!, 'ranking')
		await settle()

		expect(text(document.querySelector('main'))).toContain('Search ranking ignores recency')
		expect(text(document.querySelector('main'))).not.toContain('Make the work legible')

		await click(named('Clear filters'))
		await settle()

		expect(text(document.querySelector('main'))).toContain('Make the work legible')
	})

	it('opens the board from the list header', async () => {
		const { history } = await mountApp(tickets())

		await click(named('Board'))

		expect(history.get()).toBe(`${tickets()}?view=board`)
	})

	it('hides and restores a column', async () => {
		await mountApp(`${tickets()}?view=board`)

		await click(named('Columns'))
		const label = [...document.querySelectorAll('[role="group"] label')].find(
			element => text(element).trim() === 'Pending',
		)!
		const checkbox = label.querySelector<HTMLInputElement>('input')!

		checkbox.click()
		await settle()
		expect(document.querySelector('section[aria-label="Pending"]')).toBeNull()

		checkbox.click()
		await settle()
		expect(document.querySelector('section[aria-label="Pending"]')).not.toBeNull()
	})

	it('switches back to the list', async () => {
		const { history } = await mountApp(`${tickets()}?view=board`)

		await click(named('List'))

		expect(history.get()).toBe('/projects/folio/tickets')
	})
})

describe('map view', () => {
	const base = DEMO_TICKETS[0]!
	const child = (id: string, overrides: Partial<(typeof DEMO_TICKETS)[number]>) => ({
		...base,
		id,
		slug: id,
		parentId: 'map-root',
		dependsOn: [],
		tags: [],
		note: '',
		resolution: '',
		...overrides,
	})
	const mapTickets = [
		...DEMO_TICKETS,
		{
			...base,
			id: 'map-root',
			slug: 'map-root',
			title: 'Map the work',
			wayfinder: 'map' as const,
			status: 'in_progress' as const,
		},
		child('research-edges', { title: 'Research the edges', status: 'open' as const, wayfinder: 'research' as const }),
		child('draw-nodes', { title: 'Draw the nodes', status: 'in_progress' as const }),
		child('dense-graph', { title: 'How dense it gets', status: 'blocked' as const }),
		child('pick-layout', { title: 'Pick the layout', status: 'done' as const, wayfinder: 'prototype' as const }),
		child('graph-library', { title: 'Graph library', status: 'cancelled' as const }),
	]

	it('draws the map nodes and the frontier groups', async () => {
		const { history } = await mountApp(`${tickets()}?view=map`, { tickets: createFixtureTickets(mapTickets) })

		expect(text(document.body)).toContain('Map the work')
		for (const group of ['Takeable', 'Blocked', 'Claimed', 'Decisions so far', 'Out of scope']) {
			expect(text(document.body)).toContain(group)
		}
		expect(text(document.body)).toContain('Research the edges')
		expect(text(document.body)).toContain('Pick the layout')

		await click(linkTo('/projects/folio/tickets/research-edges'))

		expect(history.get()).toBe('/projects/folio/tickets/research-edges')
	})

	it('computes the hovered ancestry once for a 51-node map', async () => {
		const root = { ...base, id: 'map-root', slug: 'map-root', wayfinder: 'map' as const }
		const children = Array.from({ length: 50 }, (_, index) => child('child-' + index, {}))
		await mountApp(`${tickets()}?view=map`, { tickets: createFixtureTickets([root, ...children]) })
		expect(document.querySelectorAll('[data-node]')).toHaveLength(51)
		const ancestry = vi.spyOn(ticketDomain, 'ticketAncestry')
		document.querySelector('[data-node="child-0"]')!.dispatchEvent(new MouseEvent('mouseenter'))
		await settle()
		expect(ancestry).toHaveBeenCalledTimes(1)
		expect(document.querySelector('[data-node="child-1"]')?.className).toContain('opacity-40')
	})

	it('dims the nodes off the hovered path', async () => {
		await mountApp(`${tickets()}?view=map`, { tickets: createFixtureTickets(mapTickets) })
		const node = (id: string) => document.querySelector<HTMLElement>(`[data-node="${id}"]`)!

		node('research-edges').dispatchEvent(new MouseEvent('mouseenter'))
		await settle()

		expect(node('draw-nodes').className).toContain('opacity-40')
		expect(node('dense-graph').className).toContain('opacity-40')
		expect(node('map-root').className).not.toContain('opacity-40')
		expect(node('research-edges').className).not.toContain('opacity-40')
	})

	it('draws the connectors from the root to its children', async () => {
		await mountApp(`${tickets()}?view=map`, { tickets: createFixtureTickets(mapTickets) })

		expect(document.querySelector('[data-connector="stem"]')).not.toBeNull()
		expect(document.querySelector('[data-connector="bus"]')).not.toBeNull()
		expect(document.querySelectorAll('[data-connector="stub"]')).toHaveLength(5)
	})

	it('explains how to make a map when the project has none', async () => {
		await mountApp(`${tickets()}?view=map`)

		expect(text(document.body)).toContain('No map ticket in this project')
		expect(text(document.body)).toContain('--wayfinder map')
	})

	it('switches to the map from the tree', async () => {
		const { history } = await mountApp(tickets())

		await click(named('Map'))

		expect(history.get()).toBe('/projects/folio/tickets?view=map')
	})
})

describe('composer sheet', () => {
	it('creates a child ticket under the focused ticket', async () => {
		const { history } = await mountApp(tickets('plan-the-graph-view'))

		await click(named('New'))
		expect(text(document.querySelector('[role="dialog"]'))).toContain('Under Plan the graph view')
		await type(document.querySelector<HTMLInputElement>('#ticket-title'), 'Child from the sheet')
		await type(document.querySelector<HTMLInputElement>('#ticket-tags'), 'ui, spike')
		await click(named('Create ticket'))

		expect(history.get()).toBe(tickets('child-from-the-sheet'))
		expect(text(detail())).toContain('Plan the graph view')
		expect(text(detail())).toContain('ui')
		expect(text(detail())).toContain('spike')
	})

	it('submits with cmd+enter', async () => {
		const { history } = await mountApp(tickets())

		await click(named('New'))
		const title = document.querySelector<HTMLInputElement>('#ticket-title')!
		await type(title, 'Filed from the keyboard')
		title.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', metaKey: true, bubbles: true }))
		await settle()

		expect(history.get()).toBe(tickets('filed-from-the-keyboard'))
	})
})

describe('assignee and due date', () => {
	const trigger = (label: string) => document.querySelector<HTMLButtonElement>(`button[aria-label^="${label}:"]`)
	const field = (label: string) => document.querySelector<HTMLInputElement>(`main input[aria-label="${label}"]`)
	const enter = async (label: string, value: string, key = 'Enter') => {
		await click(trigger(label))
		await type(field(label), value)
		await press(key, field(label)!)
	}

	it('assigns the ticket to the current user and lists it in My work', async () => {
		const { history } = await mountApp(tickets('plan-the-graph-view'))

		await click(trigger('Assignee'))
		await click(named('Assign to me'))

		expect(text(trigger('Assignee'))).toBe('Demo User')
		history.set({ value: '/my-work' })
		await settle()
		expect(text(document.querySelector('main'))).toContain('Plan the graph view')
	})

	it('saves and clears the due date', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await enter('Due date', '2026-12-24')
		expect(text(trigger('Due date'))).toBe('due 24 Dec 2026')

		await enter('Due date', '')
		expect(text(trigger('Due date'))).toBe('no due date')
	})

	it('saves today when the date it shows is confirmed', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await click(trigger('Due date'))
		const shown = field('Due date')!.value
		await press('Enter', field('Due date')!)

		expect(shown).toBe('2026-12-05')
		expect(text(trigger('Due date'))).toBe('due 5 Dec 2026')
	})

	it('sets no due date when the field closes without a change', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await click(trigger('Due date'))
		field('Due date')?.blur()
		await settle()

		expect(text(trigger('Due date'))).toBe('no due date')
	})

	it('clears the due date with one button', async () => {
		await mountApp(tickets('plan-the-graph-view'))
		await enter('Due date', '2026-12-24')

		await click(trigger('Due date'))
		await click(named('Clear date'))

		expect(text(trigger('Due date'))).toBe('no due date')
	})

	it('saves the assignee when the field loses focus', async () => {
		await mountApp(tickets('plan-the-graph-view'))

		await click(trigger('Assignee'))
		await type(field('Assignee'), ' sam ')
		field('Assignee')?.blur()
		await settle()

		expect(text(trigger('Assignee'))).toBe('sam')
	})

	it('keeps the assignee on Escape', async () => {
		const port = createFixtureTickets()
		const edit = vi.fn<TicketsPort['edit']>(port.edit)
		await mountApp(tickets('plan-the-graph-view'), { tickets: { ...port, edit } })

		await enter('Assignee', 'nobody', 'Escape')

		expect(text(trigger('Assignee'))).toBe('unassigned')
		expect(edit).not.toHaveBeenCalled()
	})

	it('creates a ticket with an assignee and a due date', async () => {
		await mountApp(tickets())

		await click(named('New'))
		await type(document.querySelector<HTMLInputElement>('#ticket-title'), 'Write the release notes')
		await click(named('Assign to me'))
		expect(document.querySelector('input#ticket-due')).toBeNull()
		await click(named('Add due date'))
		expect(document.querySelector<HTMLInputElement>('#ticket-due')?.value).toBe('2026-12-05')
		await type(document.querySelector<HTMLInputElement>('#ticket-due'), '2026-12-24')
		await click(named('Create ticket'))

		expect(text(trigger('Assignee'))).toBe('Demo User')
		expect(text(trigger('Due date'))).toBe('due 24 Dec 2026')
	})
})

describe('full page', () => {
	it('reads the ticket with its properties', async () => {
		await mountApp(`${tickets('how-dense-does-the-graph-get')}/full`)

		expect(text(document.querySelector('main h1'))).toBe('How dense does the graph get')
		expect(text(document.querySelector('main'))).toContain('Read-only view')
		expect(text(document.querySelector('main'))).toContain('Properties')
		expect(text(document.querySelector('main'))).toContain('research')
		expect(text(document.querySelector('main'))).toContain('A hand-rolled layout is fine')
	})

	it('returns to the ticket in the list', async () => {
		const { history } = await mountApp(`${tickets('how-dense-does-the-graph-get')}/full`)

		await click(named('Open in the list'))

		expect(history.get()).toBe(tickets('how-dense-does-the-graph-get'))
	})

	it('opens from the ticket header', async () => {
		const { history } = await mountApp(tickets('how-dense-does-the-graph-get'))

		await click(named('Full page'))

		expect(history.get()).toBe(`${tickets('how-dense-does-the-graph-get')}/full`)
	})
})

describe('keyboard', () => {
	it('opens the first ticket with j and moves down and up with j and k', async () => {
		const { history } = await mountApp(tickets())

		await press('j')
		expect(history.get()).toBe(tickets('make-the-work-legible'))

		await press('j')
		expect(history.get()).toBe(tickets('search-ranking-ignores-recency'))

		await press('j')
		expect(history.get()).toBe(tickets('search-ranking-ignores-recency'))

		await press('k')
		expect(history.get()).toBe(tickets('make-the-work-legible'))
	})

	it('expands with the right arrow, goes to the parent and collapses with the left arrow', async () => {
		const { history } = await mountApp(tickets('make-the-work-legible'))

		await press('ArrowRight')
		expect(treeTitles()).toContain('Plan the graph view')

		await press('j')
		expect(history.get()).toBe(tickets('plan-the-graph-view'))

		await press('ArrowLeft')
		expect(history.get()).toBe(tickets('make-the-work-legible'))
		expect(treeTitles()).toContain('Plan the graph view')

		await press('ArrowLeft')
		expect(treeTitles()).toEqual(['Make the work legible', 'Search ranking ignores recency'])
	})

	it('ignores keys with a modifier', async () => {
		const { history } = await mountApp(tickets())

		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'j', metaKey: true, bubbles: true }))

		expect(history.get()).toBe(tickets())
	})
})
