import { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { err, ok, type Safe } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { createActor, fromPromise, waitFor } from 'xstate'
import { type ShellData, shellMachine } from './shell.machine'

const data: ShellData = {
	workspace: { name: 'demo', root: '/demo', projects: 0, tickets: 0 },
	projects: [],
	unread: 2,
	failedChecks: 1,
}

type Load = () => Promise<Safe<ShellData, WorkspaceError>>
type Open = (path: string) => Promise<Safe<ShellData, WorkspaceError>>

const run = ({ load = vi.fn<Load>(async () => ok(data)), open = vi.fn<Open>(async () => ok(data)) } = {}) => {
	const machine = shellMachine.provide({
		actors: {
			load: fromPromise(() => load()),
			open: fromPromise(({ input }: { input: string }) => open(input)),
		},
	})
	return { actor: createActor(machine).start(), load, open }
}

describe('shellMachine', () => {
	it('loads the open workspace', async () => {
		const { actor } = run()

		const snapshot = await waitFor(actor, state => state.matches('ready'))

		expect(snapshot.context.data).toEqual(data)
	})

	it('asks for a folder when no workspace is open', async () => {
		const { actor } = run({ load: vi.fn<Load>(async () => err(WorkspaceError.NotOpen)) })

		const snapshot = await waitFor(actor, state => state.matches('closed'))

		expect(snapshot.context.openError).toBeUndefined()
	})

	it('opens a folder and keeps the reason when it fails', async () => {
		const open = vi.fn<Open>().mockResolvedValueOnce(err(WorkspaceError.NotFound)).mockResolvedValueOnce(ok(data))
		const { actor } = run({ load: vi.fn<Load>(async () => err(WorkspaceError.NotOpen)), open })
		await waitFor(actor, state => state.matches('closed'))

		actor.send({ type: 'OPEN', path: '/missing' })
		const refused = await waitFor(actor, state => state.matches('closed') && state.context.openError !== undefined)
		expect(refused.context.openError).toBe(WorkspaceError.NotFound)

		actor.send({ type: 'OPEN', path: '/demo' })
		const opened = await waitFor(actor, state => state.matches('ready'))
		expect(open).toHaveBeenLastCalledWith('/demo')
		expect(opened.context.openError).toBeUndefined()
	})

	it('waits for a retry when loading fails', async () => {
		const load = vi.fn<Load>().mockResolvedValueOnce(err(WorkspaceError.Unavailable)).mockResolvedValueOnce(ok(data))
		const { actor } = run({ load })
		await waitFor(actor, state => state.matches('failed'))

		actor.send({ type: 'RETRY' })

		await waitFor(actor, state => state.matches('ready'))
		expect(load).toHaveBeenCalledTimes(2)
	})
})
