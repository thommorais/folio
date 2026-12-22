import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { err, ok, type Safe } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { createActor, fromPromise, waitFor } from 'xstate'
import { type SaveInput, type TicketDetail, ticketDetailMachine } from './ticket-detail.machine'

const detail = (slug: string): TicketDetail => ({
	ticket: { slug } as Ticket,
	entries: [],
	plans: [],
	decisions: [],
	events: [],
	interviews: [],
})

type Input = { project: string; ticket: string }
type Load = (input: Input) => Promise<Safe<TicketDetail, TicketsError>>
type Save = (input: SaveInput) => Promise<Safe<Ticket, TicketsError>>

const run = (
	load = vi.fn<Load>(async ({ ticket }) => ok(detail(ticket))),
	save = vi.fn<Save>(async ({ ticket }) => ok({ slug: ticket, title: 'Renamed' } as Ticket)),
) => {
	const saved = vi.fn<(ticket: Ticket) => void>()
	const machine = ticketDetailMachine.provide({
		actors: {
			load: fromPromise(({ input }: { input: Input }) => load(input)),
			save: fromPromise(({ input }: { input: SaveInput }) => save(input)),
		},
		actions: { saved: ({ event }) => saved((event as unknown as { output: { data: Ticket } }).output.data) },
	})
	const actor = createActor(machine).start()
	actor.send({ type: 'SELECT', project: 'folio', ticket: 'a' })
	return { actor, load, save, saved }
}

describe('ticketDetailMachine', () => {
	it('loads the ticket and its entries', async () => {
		const { actor } = run()

		expect((await waitFor(actor, state => state.matches('ready'))).context.data).toEqual(detail('a'))
	})

	it('does not reload when the same ticket is selected again', async () => {
		const { actor, load } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'SELECT', project: 'folio', ticket: 'a' })

		expect(actor.getSnapshot().matches('ready')).toBe(true)
		expect(load).toHaveBeenCalledTimes(1)
	})

	it('shows a ticket that no longer exists as gone', async () => {
		const { actor } = run(vi.fn<Load>(async () => err(TicketsError.NotFound)))

		await waitFor(actor, state => state.matches('gone'))
	})

	it('loads another ticket when the selection changes', async () => {
		const { actor, load } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'SELECT', project: 'folio', ticket: 'b' })

		const snapshot = await waitFor(actor, state => state.matches('ready') && state.context.ticket === 'b')
		expect(snapshot.context.data).toEqual(detail('b'))
		expect(load).toHaveBeenLastCalledWith({ project: 'folio', ticket: 'b' })
	})

	it('waits for a retry when loading fails', async () => {
		const load = vi
			.fn<Load>()
			.mockResolvedValueOnce(err(TicketsError.Unavailable))
			.mockResolvedValueOnce(ok(detail('a')))
		const { actor } = run(load)
		await waitFor(actor, state => state.matches('failed'))

		actor.send({ type: 'RETRY' })

		await waitFor(actor, state => state.matches('ready'))
	})

	it('saves a change and shows the saved ticket', async () => {
		const { actor, save, saved } = run()
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'CHANGE', change: { kind: 'edit', edit: { title: 'Renamed' } } })

		const snapshot = await waitFor(
			actor,
			state => state.matches('ready') && state.context.data?.ticket.title === 'Renamed',
		)
		expect(save).toHaveBeenCalledWith({
			project: 'folio',
			ticket: 'a',
			change: { kind: 'edit', edit: { title: 'Renamed' } },
		})
		expect(saved).toHaveBeenCalledWith({ slug: 'a', title: 'Renamed' })
		expect(snapshot.context.saveError).toBeUndefined()
	})

	it('keeps the ticket and the reason when a change fails', async () => {
		const save = vi.fn<Save>().mockResolvedValueOnce(err(TicketsError.Conflict))
		const { actor, saved } = run(undefined, save)
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'CHANGE', change: { kind: 'status', status: 'open' } })

		const snapshot = await waitFor(actor, state => state.matches('ready') && state.context.saveError !== undefined)
		expect(snapshot.context.saveError).toBe(TicketsError.Conflict)
		expect(snapshot.context.data).toEqual(detail('a'))
		expect(saved).not.toHaveBeenCalled()
	})

	it('clears the last failure when the next change starts', async () => {
		const save = vi
			.fn<Save>()
			.mockResolvedValueOnce(err(TicketsError.Invalid))
			.mockResolvedValueOnce(ok({ slug: 'a', title: 'Fixed' } as Ticket))
		const { actor } = run(undefined, save)
		await waitFor(actor, state => state.matches('ready'))
		actor.send({ type: 'CHANGE', change: { kind: 'edit', edit: { title: '' } } })
		await waitFor(actor, state => state.context.saveError !== undefined)

		actor.send({ type: 'CHANGE', change: { kind: 'edit', edit: { title: 'Fixed' } } })

		expect(actor.getSnapshot().context.saveError).toBeUndefined()
		await waitFor(actor, state => state.matches('ready') && state.context.data?.ticket.title === 'Fixed')
	})

	it('ignores a change while the ticket loads', async () => {
		const { actor, save } = run()

		actor.send({ type: 'CHANGE', change: { kind: 'status', status: 'done' } })

		await waitFor(actor, state => state.matches('ready'))
		expect(save).not.toHaveBeenCalled()
	})

	describe('refresh', () => {
		const changed = { ...detail('a'), ticket: { slug: 'a', title: 'Changed' } as Ticket }

		it('keeps the ticket until the new data arrives', async () => {
			const load = vi
				.fn<Load>()
				.mockResolvedValueOnce(ok(detail('a')))
				.mockResolvedValueOnce(ok(changed))
			const { actor } = run(load)
			await waitFor(actor, state => state.matches('ready'))

			actor.send({ type: 'REFRESH' })
			expect(actor.getSnapshot().matches('loading')).toBe(false)
			expect(actor.getSnapshot().context.data).toEqual(detail('a'))

			await waitFor(actor, state => state.matches('ready'))
			expect(actor.getSnapshot().context.data).toEqual(changed)
		})

		it('keeps the ticket when the reload fails and shows a deleted ticket as gone', async () => {
			const load = vi
				.fn<Load>()
				.mockResolvedValueOnce(ok(detail('a')))
				.mockResolvedValueOnce(err(TicketsError.Unavailable))
				.mockResolvedValueOnce(err(TicketsError.NotFound))
			const { actor } = run(load)
			await waitFor(actor, state => state.matches('ready'))

			actor.send({ type: 'REFRESH' })
			await waitFor(actor, state => state.matches('ready'))
			expect(actor.getSnapshot().context.data).toEqual(detail('a'))

			actor.send({ type: 'REFRESH' })
			await waitFor(actor, state => state.matches('gone'))
		})

		it('saves a change during a reload and drops the old data', async () => {
			let finish: (result: Safe<TicketDetail, TicketsError>) => void = () => {}
			const old = new Promise<Safe<TicketDetail, TicketsError>>(resolve => {
				finish = resolve
			})
			const load = vi
				.fn<Load>()
				.mockResolvedValueOnce(ok(detail('a')))
				.mockReturnValueOnce(old)
			const { actor } = run(load)
			await waitFor(actor, state => state.matches('ready'))
			actor.send({ type: 'REFRESH' })

			actor.send({ type: 'CHANGE', change: { kind: 'edit', edit: { title: 'Renamed' } } })
			finish(ok(detail('a')))

			await waitFor(actor, state => state.matches('ready'))
			expect(actor.getSnapshot().context.data?.ticket.title).toBe('Renamed')
		})
	})
})
