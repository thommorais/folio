import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { ok } from '@thom/folio-domain/lib/result'
import { anIssue } from '@thom/folio-domain/test/records'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { StatusMenu } from './status-menu'

vi.mock('@journ/bloom/toast', () => ({ Toast: { show: { success: vi.fn(), error: vi.fn() } } }))

afterEach(() => {
	cleanup()
	vi.resetAllMocks()
})

const mount = () => {
	const setStatus = vi.fn(async () => ok(undefined))
	const container = { issues: { setStatus } } as unknown as Container

	render(
		<ContainerProvider container={container}>
			<StatusMenu issue={anIssue('i1')} />
		</ContainerProvider>,
	)

	return { setStatus, user: userEvent.setup() }
}

const askToCancel = async (user: ReturnType<typeof userEvent.setup>) => {
	await user.click(screen.getByRole('button', { name: 'Change status' }))
	await user.click(screen.getByRole('menuitem', { name: /Cancelled/ }))
}

describe('StatusMenu', () => {
	it('moves focus to Keep when it asks to cancel', async () => {
		const { user, setStatus } = mount()

		await askToCancel(user)

		expect(screen.getByText('Cancel this issue? It cannot be reopened.')).toBeDefined()
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Keep' })))
		expect(setStatus).not.toHaveBeenCalled()
	})

	it('cancels the issue with the keyboard alone', async () => {
		const { user, setStatus } = mount()

		await askToCancel(user)
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Keep' })))
		await user.keyboard('{ArrowDown}{Enter}')

		await waitFor(() => expect(setStatus).toHaveBeenCalledWith('i1', 'cancelled'))
	})

	it('goes back to the choices on Keep', async () => {
		const { user, setStatus } = mount()

		await askToCancel(user)
		await user.click(screen.getByRole('menuitem', { name: 'Keep' }))

		expect(screen.getByRole('menuitem', { name: /Cancelled/ })).toBeDefined()
		expect(setStatus).not.toHaveBeenCalled()
	})
})
