import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ContainerProvider, type Container } from '@thom/folio-ui/app/container'
import { err, ok } from '@thom/folio-domain/lib/result'
import { anIssue } from '@thom/folio-domain/test/records'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { EditIssueSheet } from './edit-issue-sheet'

const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }))
vi.mock('@journ/bloom/toast', () => ({ Toast: { show: toast } }))

afterEach(() => {
	cleanup()
	vi.resetAllMocks()
})

const open = (
	update: ReturnType<typeof vi.fn>,
	issue = anIssue('i1', { title: 'Old', body: 'Body', priority: 'low' }),
) => {
	const onOpenChange = vi.fn()
	const container = { issues: { update } } as unknown as Container

	render(
		<ContainerProvider container={container}>
			<EditIssueSheet issue={issue} open onOpenChange={onOpenChange} />
		</ContainerProvider>,
	)

	return { onOpenChange }
}

const field = (label: string) => screen.getByLabelText(label) as HTMLInputElement

describe('EditIssueSheet', () => {
	it('starts from the current values', () => {
		open(vi.fn(), anIssue('i1', { title: 'Old', body: 'Body', priority: 'high', size: 3 }))

		expect(field('Title').value).toBe('Old')
		expect(field('Description').value).toBe('Body')
		expect(field('Priority').value).toBe('high')
		expect(field('Size').value).toBe('3')
	})

	it('starts unsized when the issue has no size', () => {
		open(vi.fn())

		expect(field('Size').value).toBe('')
	})

	it('titles the sheet', () => {
		open(vi.fn(), anIssue('i1'))

		expect(screen.getByText('Edit ticket')).toBeDefined()
	})

	it('saves the trimmed title with the other fields and closes', async () => {
		const update = vi.fn(async () => ok(undefined))
		const { onOpenChange } = open(update)
		const user = userEvent.setup()

		await user.clear(field('Title'))
		await user.type(field('Title'), '  New  ')
		await user.selectOptions(field('Priority'), 'high')
		await user.selectOptions(field('Size'), '5')
		await user.click(screen.getByRole('button', { name: 'Save' }))

		await waitFor(() => expect(onOpenChange).toHaveBeenCalledWith(false))
		expect(update).toHaveBeenCalledWith('i1', { title: 'New', body: 'Body', priority: 'high', size: 5 })
		expect(toast.success).toHaveBeenCalledWith('Saved.')
	})

	it('sends a null size when Unsized is chosen', async () => {
		const update = vi.fn(async () => ok(undefined))
		open(update, anIssue('i1', { size: 8 }))
		const user = userEvent.setup()

		await user.selectOptions(field('Size'), '')
		await user.click(screen.getByRole('button', { name: 'Save' }))

		await waitFor(() => expect(update).toHaveBeenCalled())
		expect(update).toHaveBeenCalledWith('i1', expect.objectContaining({ size: null }))
	})

	it('asks for a title when Save is pressed with a blank one', async () => {
		const update = vi.fn()
		open(update)
		const user = userEvent.setup()

		await user.clear(field('Title'))
		await user.click(screen.getByRole('button', { name: 'Save' }))

		expect(screen.getByText('Add a title.')).toBeDefined()
		expect(field('Title').getAttribute('aria-invalid')).toBe('true')
		expect(document.activeElement).toBe(field('Title'))
		expect(update).not.toHaveBeenCalled()
	})

	it('shows the error and stays open when the save fails', async () => {
		const update = vi.fn(async () => err(new Error('Could not save the issue: slug taken')))
		const { onOpenChange } = open(update)
		const user = userEvent.setup()

		await user.click(screen.getByRole('button', { name: 'Save' }))

		expect(await screen.findByText('Could not save the issue: slug taken')).toBeDefined()
		expect(onOpenChange).not.toHaveBeenCalled()
		expect(toast.success).not.toHaveBeenCalled()
	})
})
