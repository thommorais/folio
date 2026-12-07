import { err, ok, type Safe } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { createActor, fromPromise, waitFor } from 'xstate'
import { type HomeData, homeMachine } from './home.machine'

const data: HomeData = { needsYou: [], projects: [], recent: [] }

type Load = () => Promise<Safe<HomeData, string>>

const run = (load = vi.fn<Load>(async () => ok(data))) => {
	const machine = homeMachine.provide({ actors: { load: fromPromise(() => load()) } })
	return { actor: createActor(machine).start(), load }
}

describe('homeMachine', () => {
	it('loads the home sections', async () => {
		const { actor } = run()

		expect((await waitFor(actor, state => state.matches('ready'))).context.data).toEqual(data)
	})

	it('keeps the last data while it reloads and after a failed reload', async () => {
		const load = vi.fn<Load>().mockResolvedValueOnce(ok(data)).mockResolvedValueOnce(err('unavailable'))
		const { actor } = run(load)
		await waitFor(actor, state => state.matches('ready'))

		actor.send({ type: 'RETRY' })

		const failed = await waitFor(actor, state => state.matches('failed'))
		expect(failed.context.data).toEqual(data)
	})
})
