import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { err, ok } from '@thom/folio-domain/lib/result'
import { anIssue } from '@thom/folio-domain/test/records'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { ResolveSheet } from './resolve-sheet'

const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }))
vi.mock('@journ/bloom/toast', () => ({ Toast: { show: toast } }))

afterEach(() => {
	cleanup()
	vi.resetAllMocks()
})

const open = (resolve: ReturnType<typeof vi.fn>) => {
	const onOpenChange = vi.fn()
	const container = { issues: { resolve } } as unknown as Container

	render(
		<ContainerProvider container={container}>
			<ResolveSheet issue={anIssue('i1', { wayfinder: 'research' })} open onOpenChange={onOpenChange} />
		</ContainerProvider>,
	)

	return { onOpenChange }
}

describe('ResolveSheet', () => {
	it('asks for an answer before resolving', async () => {
		const resolve = vi.fn()
		open(resolve)
		const user = userEvent.setup()

		await user.click(screen.getByRole('button', { name: 'Resolve' }))

		expect(screen.getByText('Write the answer first.')).toBeDefined()
		expect(document.activeElement).toBe(screen.getByLabelText('Answer'))
		expect(resolve).not.toHaveBeenCalled()
	})

	it('asks for an answer before ruling out', async () => {
		const resolve = vi.fn()
		open(resolve)
		const user = userEvent.setup()

		await user.click(screen.getByRole('button', { name: 'Rule out of scope' }))

		expect(screen.getByText('Write the answer first.')).toBeDefined()
		expect(screen.queryByText('Cancel this ticket? It cannot be reopened.')).toBeNull()
		expect(resolve).not.toHaveBeenCalled()
	})

	it('goes back from the rule-out confirmation on Keep', async () => {
		const resolve = vi.fn()
		open(resolve)
		const user = userEvent.setup()

		await user.type(screen.getByLabelText('Answer'), 'No map needs it.')
		await user.click(screen.getByRole('button', { name: 'Rule out of scope' }))
		await user.click(screen.getByRole('button', { name: 'Keep' }))

		expect(screen.getByRole('button', { name: 'Rule out of scope' })).toBeDefined()
		expect(resolve).not.toHaveBeenCalled()
	})

	it('resolves with the trimmed answer and the reasoning, then closes', async () => {
		const resolve = vi.fn(async () => ok(undefined))
		const { onOpenChange } = open(resolve)
		const user = userEvent.setup()

		await user.type(screen.getByLabelText('Answer'), '  A graph.  ')
		await user.type(screen.getByLabelText('Reasoning'), 'The tree hides blockers.')
		await user.click(screen.getByRole('button', { name: 'Resolve' }))

		await waitFor(() => expect(onOpenChange).toHaveBeenCalledWith(false))
		expect(resolve).toHaveBeenCalledWith('p1', 'i1', {
			answer: 'A graph.',
			detail: 'The tree hides blockers.',
			status: 'done',
		})
		expect(toast.success).toHaveBeenCalledWith('Answer recorded.')
	})

	it('cancels when ruled out of scope', async () => {
		const resolve = vi.fn(async () => ok(undefined))
		const { onOpenChange } = open(resolve)
		const user = userEvent.setup()

		await user.type(screen.getByLabelText('Answer'), 'No map needs it.')
		await user.click(screen.getByRole('button', { name: 'Rule out of scope' }))

		expect(screen.getByText('Cancel this ticket? It cannot be reopened.')).toBeDefined()
		expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Keep' }))
		expect(resolve).not.toHaveBeenCalled()

		await user.click(screen.getByRole('button', { name: 'Rule out' }))

		await waitFor(() => expect(onOpenChange).toHaveBeenCalledWith(false))
		expect(resolve).toHaveBeenCalledWith('p1', 'i1', { answer: 'No map needs it.', detail: '', status: 'cancelled' })
		expect(toast.success).toHaveBeenCalledWith('Ruled out.')
	})

	it('stays open and shows the server error', async () => {
		const resolve = vi.fn(async () => err(new Error('2 children are still open')))
		const { onOpenChange } = open(resolve)
		const user = userEvent.setup()

		await user.type(screen.getByLabelText('Answer'), 'A.')
		await user.click(screen.getByRole('button', { name: 'Resolve' }))

		expect(await screen.findByText('2 children are still open')).toBeDefined()
		expect(onOpenChange).not.toHaveBeenCalled()
	})
})
