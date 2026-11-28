import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { err, ok } from '@thom/folio-domain/lib/result'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { ReviseForm } from './revise-form'
import { aDecision } from './test-records'

const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }))
vi.mock('@journ/bloom/toast', () => ({ Toast: { show: toast } }))

afterEach(() => {
	cleanup()
	vi.resetAllMocks()
})

const open = (revise: ReturnType<typeof vi.fn>) => {
	const onDone = vi.fn()
	const container = { decisions: { revise } } as unknown as Container
	render(
		<ContainerProvider container={container}>
			<ReviseForm decision={aDecision(7)} project='acme/web/folio' onDone={onDone} />
		</ContainerProvider>,
	)
	return { onDone }
}

describe('ReviseForm', () => {
	it('starts from the current content', () => {
		open(vi.fn())

		expect((screen.getByLabelText('Title') as HTMLInputElement).value).toBe('Decision 7')
		expect((screen.getByLabelText('Chosen option') as HTMLSelectElement).value).toBe('b')
		expect((screen.getByLabelText('Reason') as HTMLTextAreaElement).value).toBe('Edges show blockers.')
		expect(screen.queryByLabelText('Outcome')).toBeNull()
		expect(screen.getByRole('button', { name: 'Save as version 2' })).toBeTruthy()
	})

	it('asks for a title instead of saving without one', async () => {
		const revise = vi.fn()
		open(revise)
		const user = userEvent.setup()

		await user.clear(screen.getByLabelText('Title'))
		await user.click(screen.getByRole('button', { name: 'Save as version 2' }))

		expect(screen.getByText('Add a title.')).toBeTruthy()
		expect(document.activeElement).toBe(screen.getByLabelText('Title'))
		expect(revise).not.toHaveBeenCalled()
	})

	it('asks for the outcome when no option is chosen', async () => {
		const revise = vi.fn()
		open(revise)
		const user = userEvent.setup()

		await user.selectOptions(screen.getByLabelText('Chosen option'), '')
		await user.clear(screen.getByLabelText('Outcome'))
		await user.click(screen.getByRole('button', { name: 'Save as version 2' }))

		expect(screen.getByText('Write the outcome.')).toBeTruthy()
		expect(document.activeElement).toBe(screen.getByLabelText('Outcome'))
		expect(revise).not.toHaveBeenCalled()
	})

	it('saves a written outcome when no option is chosen, then closes', async () => {
		const revise = vi.fn(async () => ok(aDecision(7, { version: 2 })))
		const { onDone } = open(revise)
		const user = userEvent.setup()

		await user.selectOptions(screen.getByLabelText('Chosen option'), '')
		await user.clear(screen.getByLabelText('Outcome'))
		await user.type(screen.getByLabelText('Outcome'), 'A tree with links')
		await user.type(screen.getByLabelText('Good consequences'), 'one view{enter}{enter}fewer tickets')
		await user.click(screen.getByRole('button', { name: 'Save as version 2' }))

		await waitFor(() => expect(onDone).toHaveBeenCalled())
		expect(revise).toHaveBeenCalledWith(
			'acme/web/folio',
			7,
			expect.objectContaining({
				chosen: undefined,
				outcome: 'A tree with links',
				positive: ['one view', 'fewer tickets'],
				options: aDecision(7).content.options,
			}),
		)
		expect(toast.success).toHaveBeenCalledWith('ADR-0007 saved as version 2.')
	})

	it('stays open and shows the server error', async () => {
		const revise = vi.fn(async () => err(new Error('Could not save the revision: the decision is accepted')))
		const { onDone } = open(revise)

		await userEvent.setup().click(screen.getByRole('button', { name: 'Save as version 2' }))

		expect(await screen.findByText('Could not save the revision: the decision is accepted')).toBeTruthy()
		expect(onDone).not.toHaveBeenCalled()
	})

	it('cancels without saving', async () => {
		const revise = vi.fn()
		const { onDone } = open(revise)

		await userEvent.setup().click(screen.getByRole('button', { name: 'Cancel' }))

		expect(onDone).toHaveBeenCalled()
		expect(revise).not.toHaveBeenCalled()
	})
})
