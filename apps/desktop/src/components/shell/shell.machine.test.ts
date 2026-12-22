import { WorkspaceError } from '@thom/desktop-core/ports/workspace'
import { err, ok, type Safe } from '@thom/safe-return'
import { describe, expect, it, vi } from 'vitest'
import { createActor, fromPromise, waitFor } from 'xstate'
import { type ShellData, shellMachine } from './shell.machine'

const data: ShellData = {
	workspace: { name: 'demo', root: '/demo', projects: 0, tickets: 0 },
	projects: [],
}

type Load = () => Promise<Safe<ShellData, WorkspaceError>>
type Open = (path: string) => Promise<Safe<ShellData, WorkspaceError>>
type Create = (input: { path: string; name: string }) => Promise<Safe<ShellData, WorkspaceError>>

const run = ({
	load = vi.fn<Load>(async () => ok(data)),
	open = vi.fn<Open>(async () => ok(data)),
	create = vi.fn<Create>(async () => ok(data)),
} = {}) => {
	const machine = shellMachine.provide({
		actors: {
			load: fromPromise(() => load()),
			open: fromPromise(({ input }: { input: string }) => open(input)),
			create: fromPromise(({ input }: { input: { path: string; name: string } }) => create(input)),
		},
	})
	return { actor: createActor(machine).start(), load, open, create }
}

const closed = () => vi.fn<Load>(async () => err(WorkspaceError.NotOpen))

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
		const open = vi.fn<Open>().mockResolvedValueOnce(err(WorkspaceError.Unavailable)).mockResolvedValueOnce(ok(data))
		const { actor } = run({ load: closed(), open })
		await waitFor(actor, state => state.matches('closed'))

		actor.send({ type: 'OPEN', path: '/locked' })
		const refused = await waitFor(actor, state => state.matches('closed') && state.context.openError !== undefined)
		expect(refused.context.openError).toBe(WorkspaceError.Unavailable)

		actor.send({ type: 'OPEN', path: '/demo' })
		const opened = await waitFor(actor, state => state.matches('ready'))
		expect(open).toHaveBeenLastCalledWith('/demo')
		expect(opened.context.openError).toBeUndefined()
	})

	it('offers to create a workspace in a folder without one', async () => {
		const open = vi.fn<Open>(async () => err(WorkspaceError.NoWorkspace))
		const { actor, create } = run({ load: closed(), open })
		await waitFor(actor, state => state.matches('closed'))

		actor.send({ type: 'OPEN', path: '/Users/someone/acme' })
		const missing = await waitFor(actor, state => state.matches('missing'))
		expect(missing.context.path).toBe('/Users/someone/acme')
		expect(missing.context.openError).toBeUndefined()

		actor.send({ type: 'CREATE', name: 'acme' })
		const created = await waitFor(actor, state => state.matches('ready'))
		expect(create).toHaveBeenCalledWith({ path: '/Users/someone/acme', name: 'acme' })
		expect(created.context.data).toEqual(data)
	})

	it('keeps the folder and the reason when creating fails', async () => {
		const open = vi.fn<Open>(async () => err(WorkspaceError.NoWorkspace))
		const create = vi.fn<Create>(async () => err(WorkspaceError.Unavailable))
		const { actor } = run({ load: closed(), open, create })
		await waitFor(actor, state => state.matches('closed'))
		actor.send({ type: 'OPEN', path: '/readonly' })
		await waitFor(actor, state => state.matches('missing'))

		actor.send({ type: 'CREATE', name: 'acme' })

		const refused = await waitFor(actor, state => state.matches('missing') && state.context.createError !== undefined)
		expect(refused.context.createError).toBe(WorkspaceError.Unavailable)
		expect(refused.context.path).toBe('/readonly')
	})

	it('opens another folder instead of creating a workspace', async () => {
		const open = vi.fn<Open>().mockResolvedValueOnce(err(WorkspaceError.NoWorkspace)).mockResolvedValueOnce(ok(data))
		const { actor, create } = run({ load: closed(), open })
		await waitFor(actor, state => state.matches('closed'))
		actor.send({ type: 'OPEN', path: '/empty' })
		await waitFor(actor, state => state.matches('missing'))

		actor.send({ type: 'OPEN', path: '/demo' })

		await waitFor(actor, state => state.matches('ready'))
		expect(open).toHaveBeenLastCalledWith('/demo')
		expect(create).not.toHaveBeenCalled()
	})

	it('goes back to the open screen from a folder without a workspace', async () => {
		const { actor } = run({ load: closed(), open: vi.fn<Open>(async () => err(WorkspaceError.NoWorkspace)) })
		await waitFor(actor, state => state.matches('closed'))
		actor.send({ type: 'OPEN', path: '/empty' })
		await waitFor(actor, state => state.matches('missing'))

		actor.send({ type: 'BACK' })

		const back = await waitFor(actor, state => state.matches('closed'))
		expect(back.context.openError).toBeUndefined()
	})

	it('waits for a retry when loading fails', async () => {
		const load = vi.fn<Load>().mockResolvedValueOnce(err(WorkspaceError.Unavailable)).mockResolvedValueOnce(ok(data))
		const { actor } = run({ load })
		await waitFor(actor, state => state.matches('failed'))

		actor.send({ type: 'RETRY' })

		await waitFor(actor, state => state.matches('ready'))
		expect(load).toHaveBeenCalledTimes(2)
	})

	describe('switching from an open workspace', () => {
		const other: ShellData = { ...data, workspace: { ...data.workspace, name: 'other', root: '/other' } }

		it('keeps the current workspace until the other one is open', async () => {
			const { actor } = run({ open: vi.fn<Open>(async () => ok(other)) })
			await waitFor(actor, state => state.matches('ready'))

			actor.send({ type: 'OPEN', path: '/other' })
			expect(actor.getSnapshot().matches('switching')).toBe(true)
			expect(actor.getSnapshot().context.data).toEqual(data)

			const opened = await waitFor(actor, state => state.matches('ready'))
			expect(opened.context.data).toEqual(other)
		})

		it('stays in the current workspace and keeps the reason when the other one does not open', async () => {
			const { actor } = run({ open: vi.fn<Open>(async () => err(WorkspaceError.Unavailable)) })
			await waitFor(actor, state => state.matches('ready'))

			actor.send({ type: 'OPEN', path: '/locked' })

			const refused = await waitFor(actor, state => state.matches('ready') && state.context.openError !== undefined)
			expect(refused.context.openError).toBe(WorkspaceError.Unavailable)
			expect(refused.context.data).toEqual(data)
		})

		it('keeps the current workspace when the next folder fails too', async () => {
			const open = vi
				.fn<Open>()
				.mockResolvedValueOnce(err(WorkspaceError.NoWorkspace))
				.mockResolvedValueOnce(err(WorkspaceError.Unavailable))
			const { actor } = run({ open })
			await waitFor(actor, state => state.matches('ready'))
			actor.send({ type: 'OPEN', path: '/empty' })
			await waitFor(actor, state => state.matches('missing'))

			actor.send({ type: 'OPEN', path: '/locked' })

			const refused = await waitFor(actor, state => state.context.openError !== undefined)
			expect(refused.matches('ready')).toBe(true)
			expect(refused.context.data).toEqual(data)
		})

		it('goes back to the current workspace from a folder without one', async () => {
			const { actor } = run({ open: vi.fn<Open>(async () => err(WorkspaceError.NoWorkspace)) })
			await waitFor(actor, state => state.matches('ready'))
			actor.send({ type: 'OPEN', path: '/empty' })
			await waitFor(actor, state => state.matches('missing'))

			actor.send({ type: 'BACK' })

			expect(actor.getSnapshot().matches('ready')).toBe(true)
			expect(actor.getSnapshot().context.data).toEqual(data)
		})
	})
})
