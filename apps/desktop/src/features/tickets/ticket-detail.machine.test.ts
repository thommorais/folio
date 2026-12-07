import type { Ticket } from '@thom/desktop-core/domain/ticket'
import { TicketsError } from '@thom/desktop-core/ports/tickets'
import { err, ok, type Safe } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { createActor, fromPromise, waitFor } from 'xstate'
import { type TicketDetail, ticketDetailMachine } from './ticket-detail.machine'

const detail = (slug: string): TicketDetail => ({
	ticket: { slug } as Ticket,
	entries: [],
})

type Input = { project: string; ticket: string }
type Load = (input: Input) => Promise<Safe<TicketDetail, TicketsError>>

const run = (load = vi.fn<Load>(async ({ ticket }) => ok(detail(ticket)))) => {
	const machine = ticketDetailMachine.provide({ actors: { load: fromPromise(({ input }: { input: Input }) => load(input)) } })
	const actor = createActor(machine).start()
	actor.send({ type: 'SELECT', project: 'folio', ticket: 'a' })
	return { actor, load }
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
		const load = vi.fn<Load>().mockResolvedValueOnce(err(TicketsError.Unavailable)).mockResolvedValueOnce(ok(detail('a')))
		const { actor } = run(load)
		await waitFor(actor, state => state.matches('failed'))

		actor.send({ type: 'RETRY' })

		await waitFor(actor, state => state.matches('ready'))
	})
})
