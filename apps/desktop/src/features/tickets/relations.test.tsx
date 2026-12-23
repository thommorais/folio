import { createFixtureTickets } from '@thom/adapter-desktop-fixtures/tickets'
import { type TicketsPort } from '@thom/desktop-core/ports/tickets'
import { describe, expect, it, vi } from 'vitest'
import { alert, click, mountApp, named, press, settle, text, type, useAppTests } from '_/test/render-app'

useAppTests()

const rail = () => document.querySelector<HTMLElement>('main aside')!
const form = () => rail().querySelector<HTMLElement>('[role="group"][aria-label="Add relation"]')
const search = () => form()!.querySelector('input')
const candidates = () => [...form()!.querySelectorAll('li button')].map(text)
const linked = (label: string) => {
	const title = [...rail().querySelectorAll('h3')].find(element => text(element) === label)
	return [...(title?.nextElementSibling?.querySelectorAll('a') ?? [])].map(text)
}
const choose = async (kind: string) => {
	const select = form()!.querySelector('select')!
	select.value = kind
	select.dispatchEvent(new Event('change', { bubbles: true }))
	await settle()
}
const mountTicket = async (slug: string) => {
	const port = createFixtureTickets()
	const edit = vi.fn<TicketsPort['edit']>(port.edit)
	await mountApp(`/projects/folio/tickets/${slug}`, { tickets: { ...port, edit } })
	return { edit, port }
}

describe('ticket relations', () => {
	it('finds a ticket and adds it with Enter', async () => {
		const { edit } = await mountTicket('plan-the-graph-view')

		await click(named('Add relation'))
		expect(document.activeElement).toBe(search())
		await type(search(), 'PROTO')
		expect(candidates()).toEqual(['Prototype the rail'])
		await press('Enter', search()!)

		expect(edit).toHaveBeenCalledWith('folio', 'plan-the-graph-view', { dependsOn: ['prototype-the-rail'] })
		expect(linked('Depends on')).toEqual(['Prototype the rail'])
		expect(form()).toBeNull()
		expect(document.activeElement).toBe(named('Add relation'))
	})

	it('writes a blocked ticket on the other ticket', async () => {
		const { edit } = await mountTicket('plan-the-graph-view')

		await click(named('Add relation'))
		await choose('blocks')
		await type(search(), 'prototype')
		await click(named('Prototype the rail', form()!))

		expect(edit).toHaveBeenCalledWith('folio', 'prototype-the-rail', { dependsOn: ['plan-the-graph-view'] })
		expect(linked('Blocks')).toEqual(['Prototype the rail'])
	})

	it('explains why a cycle is refused and keeps the form', async () => {
		const { port } = await mountTicket('plan-the-graph-view')
		await port.edit('folio', 'embed-a-graph-library', { dependsOn: ['prototype-the-rail'] })
		await port.edit('folio', 'prototype-the-rail', { dependsOn: ['plan-the-graph-view'] })

		await click(named('Add relation'))
		await type(search(), 'embed')
		await press('Enter', search()!)

		expect(text(alert())).toContain('already depends on this one')
		expect(search()?.value).toBe('embed')
		expect(linked('Depends on')).toEqual([])
	})

	it('removes a relation', async () => {
		await mountTicket('plan-the-graph-view')
		await click(named('Add relation'))
		await choose('relatedTo')
		await type(search(), 'proto')
		await press('Enter', search()!)
		expect(linked('Related to')).toEqual(['Prototype the rail'])

		await click(named('Remove relation: Prototype the rail'))

		expect(linked('Related to')).toEqual([])
		expect(text(document.body)).toContain('Relation removed')
	})

	it('closes the form with Escape', async () => {
		await mountTicket('plan-the-graph-view')
		await click(named('Add relation'))

		await press('Escape', search()!)

		expect(form()).toBeNull()
	})
})
