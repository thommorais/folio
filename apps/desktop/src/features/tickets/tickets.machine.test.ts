import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { err, ok, type Safe } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { createActor, fromPromise, waitFor } from 'xstate'
import { focusContains, shownRows, ticketsMachine } from './tickets.machine'

const ticket = (id: string, parentId?: string, archived = false): Ticket => ({
	id,
	slug: id,
	projectId: 'folio',
	title: id,
	body: '',
	status: 'open',
	priority: 'medium',
	...(parentId ? { parentId } : {}),
	dependsOn: [],
	relatedTo: [],
	tags: [],
	note: '',
	resolution: '',
	assignee: '',
	archived,
	createdAt: new Date(0),
	updatedAt: new Date(0),
})

const TICKETS = [ticket('root'), ticket('child', 'root'), ticket('leaf', 'child'), ticket('other')]

type Load = (input: { project: string; includeArchived: boolean }) => Promise<Safe<readonly Ticket[], TicketsError>>

const run = (load = vi.fn<Load>(async () => ok(TICKETS)), selected?: string) => {
	const machine = ticketsMachine.provide({
		actors: { load: fromPromise(({ input }: { input: { project: string; includeArchived: boolean } }) => load(input)) },
	})
	const actor = createActor(machine).start()
	if (selected) actor.send({ type: 'REVEAL', slug: selected })
	actor.send({ type: 'SET_PROJECT', project: 'folio' })
	return { actor, load }
}

const ids = (actor: ReturnType<typeof run>['actor']) => shownRows(actor.getSnapshot().context).map(row => row.ticket.id)

describe('ticketsMachine', () => {
	it('waits for a project before it loads', () => {
		const load = vi.fn<Load>(async () => ok(TICKETS))
		const actor = createActor(
			ticketsMachine.provide({
				actors: {
					load: fromPromise(({ input }: { input: { project: string; includeArchived: boolean } }) => load(input)),
				},
			}),
		).start()

		expect(actor.getSnapshot().matches('idle')).toBe(true)
		expect(load).not.toHaveBeenCalled()
	})

	it('does not reload when the same project is set again', async () => {
		const { actor, load } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'SET_PROJECT', project: 'folio' })

		expect(actor.getSnapshot().matches('ready')).toBe(true)
		expect(load).toHaveBeenCalledTimes(1)
	})

	it('loads the project tickets without archived ones and shows the roots', async () => {
		const { actor, load } = run()

		await waitFor(actor, state => state.matches('ready'))

		expect(load).toHaveBeenCalledWith({ project: 'folio', includeArchived: false })
		expect(ids(actor)).toEqual(['root', 'other'])
	})

	it('reveals the ancestors of the selected ticket', async () => {
		const { actor } = run(undefined, 'leaf')

		await waitFor(actor, state => state.matches('ready'))

		expect(ids(actor)).toEqual(['root', 'child', 'leaf', 'other'])
	})

	it('expands and collapses one ticket or all of them', async () => {
		const { actor } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'TOGGLE', id: 'root' })
		expect(ids(actor)).toEqual(['root', 'child', 'other'])

		actor.send({ type: 'EXPAND_ALL' })
		expect(ids(actor)).toEqual(['root', 'child', 'leaf', 'other'])

		actor.send({ type: 'COLLAPSE_ALL' })
		expect(ids(actor)).toEqual(['root', 'other'])
	})

	it('reloads with archived tickets when they are shown', async () => {
		const { actor, load } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'SET_ARCHIVED', shown: true })

		await waitFor(actor, state => state.matches('ready') && state.context.includeArchived)
		expect(load).toHaveBeenLastCalledWith({ project: 'folio', includeArchived: true })
	})

	it('reloads for another project and forgets the expanded tickets', async () => {
		const { actor, load } = run()
		await waitFor(actor, state => state.matches('ready'))
		actor.send({ type: 'TOGGLE', id: 'root' })

		actor.send({ type: 'SET_PROJECT', project: 'scenarios' })

		await waitFor(actor, state => state.matches('ready') && state.context.project === 'scenarios')
		expect(load).toHaveBeenLastCalledWith({ project: 'scenarios', includeArchived: false })
		expect(actor.getSnapshot().context.expanded.size).toBe(0)
	})

	it('shows only the focused subtree, with its children open', async () => {
		const { actor } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'FOCUS', slug: 'child' })

		expect(ids(actor)).toEqual(['child', 'leaf'])
		expect(shownRows(actor.getSnapshot().context)[0]?.depth).toBe(0)

		actor.send({ type: 'UNFOCUS' })

		expect(actor.getSnapshot().context.focus).toBeUndefined()
		expect(ids(actor)).toEqual(['root', 'child', 'leaf', 'other'])
	})

	it('opens the focused ticket once the tickets load', async () => {
		const { actor } = run()
		actor.send({ type: 'FOCUS', slug: 'child' })

		await waitFor(actor, state => state.matches('ready'))

		expect(ids(actor)).toEqual(['child', 'leaf'])
	})

	it('tells whether a ticket is inside the focused subtree', () => {
		expect(focusContains(TICKETS, 'root', 'root')).toBe(true)
		expect(focusContains(TICKETS, 'root', 'leaf')).toBe(true)
		expect(focusContains(TICKETS, 'root', 'other')).toBe(false)
		expect(focusContains(TICKETS, 'gone', 'other')).toBe(true)
	})

	it('drops the focus for another project', async () => {
		const { actor } = run()
		await waitFor(actor, state => state.matches('ready'))
		actor.send({ type: 'FOCUS', slug: 'root' })

		actor.send({ type: 'SET_PROJECT', project: 'scenarios' })

		expect(actor.getSnapshot().context.focus).toBeUndefined()
	})

	it('shows the whole tree when the focused ticket is not loaded', () => {
		const rows = shownRows({ tickets: TICKETS, expanded: new Set(), focus: 'gone' })

		expect(rows.map(row => row.ticket.id)).toEqual(['root', 'other'])
	})

	it('waits for a retry when loading fails', async () => {
		const load = vi.fn<Load>().mockResolvedValueOnce(err(TicketsError.Unavailable)).mockResolvedValueOnce(ok(TICKETS))
		const { actor } = run(load)
		await waitFor(actor, state => state.matches('failed'))

		actor.send({ type: 'RETRY' })

		await waitFor(actor, state => state.matches('ready'))
	})

	it('shows a saved ticket without reloading the list', async () => {
		const { actor, load } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'UPDATE', ticket: { ...ticket('other'), title: 'Renamed', status: 'done' } })

		const saved = actor.getSnapshot().context.tickets?.find(item => item.id === 'other')
		expect([saved?.title, saved?.status]).toEqual(['Renamed', 'done'])
		expect(actor.getSnapshot().matches('ready')).toBe(true)
		expect(load).toHaveBeenCalledTimes(1)
	})

	it('keeps the verify run when a saved ticket comes back without one', async () => {
		const verify = { runId: 'run1', passed: 3, failed: 0, at: new Date(0) }
		const { actor } = run(vi.fn<Load>(async () => ok([{ ...ticket('other'), verify }])))
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'UPDATE', ticket: { ...ticket('other'), title: 'Renamed' } })

		const saved = actor.getSnapshot().context.tickets?.find(item => item.id === 'other')
		expect([saved?.title, saved?.verify]).toEqual(['Renamed', verify])
	})

	it('drops a ticket archived while archived tickets are hidden', async () => {
		const { actor } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'UPDATE', ticket: ticket('other', undefined, true) })

		expect(ids(actor)).not.toContain('other')
	})

	it('adds a ticket it does not know yet', async () => {
		const { actor } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'UPDATE', ticket: ticket('new') })

		expect(ids(actor)).toContain('new')
	})

	describe('refresh', () => {
		const renamed = [{ ...ticket('root'), title: 'Renamed' }, ticket('child', 'root')]

		it('keeps the list and the open rows until the new data arrives', async () => {
			const load = vi.fn<Load>().mockResolvedValueOnce(ok(TICKETS)).mockResolvedValueOnce(ok(renamed))
			const { actor } = run(load, 'child')
			await waitFor(actor, state => state.matches('ready'))

			actor.send({ type: 'REFRESH' })
			expect(actor.getSnapshot().matches('loading')).toBe(false)
			expect(ids(actor)).toEqual(['root', 'child', 'other'])

			await waitFor(actor, state => state.matches('ready'))
			expect(actor.getSnapshot().context.tickets).toEqual(renamed)
			expect(ids(actor)).toEqual(['root', 'child'])
		})

		it('keeps the list when the reload fails', async () => {
			const load = vi.fn<Load>().mockResolvedValueOnce(ok(TICKETS)).mockResolvedValueOnce(err(TicketsError.Unavailable))
			const { actor } = run(load)
			await waitFor(actor, state => state.matches('ready'))

			actor.send({ type: 'REFRESH' })

			await waitFor(actor, state => state.matches('ready'))
			expect(actor.getSnapshot().context.tickets).toEqual(TICKETS)
		})

		it('reads the list again when a ticket is saved during a reload', async () => {
			let finish: (result: Safe<readonly Ticket[], TicketsError>) => void = () => {}
			const old = new Promise<Safe<readonly Ticket[], TicketsError>>(resolve => {
				finish = resolve
			})
			const saved = { ...ticket('other'), title: 'Saved' }
			const load = vi
				.fn<Load>()
				.mockResolvedValueOnce(ok(TICKETS))
				.mockReturnValueOnce(old)
				.mockResolvedValueOnce(ok([saved]))
			const { actor } = run(load)
			await waitFor(actor, state => state.matches('ready'))
			actor.send({ type: 'REFRESH' })

			actor.send({ type: 'UPDATE', ticket: saved })
			finish(ok(TICKETS))

			await waitFor(actor, state => state.matches('ready'))
			expect(load).toHaveBeenCalledTimes(3)
			expect(actor.getSnapshot().context.tickets).toEqual([saved])
		})

		it('tries again after a failed load', async () => {
			const load = vi.fn<Load>().mockResolvedValueOnce(err(TicketsError.Unavailable)).mockResolvedValueOnce(ok(TICKETS))
			const { actor } = run(load)
			await waitFor(actor, state => state.matches('failed'))

			actor.send({ type: 'REFRESH' })

			await waitFor(actor, state => state.matches('ready'))
		})
	})
})
