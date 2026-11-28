import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { FilterBar } from './filter-bar'

afterEach(cleanup)

describe('FilterBar', () => {
	it('names each chip as a remove action and removes it on click', async () => {
		const onRemove = vi.fn()

		render(<FilterBar placeholder='Search' term={undefined} onSearch={() => {}} chips={[{ key: 'done', label: 'Done', onRemove }]} />)

		await userEvent.setup().click(screen.getByRole('button', { name: 'Remove filter Done' }))

		expect(onRemove).toHaveBeenCalledTimes(1)
	})
})
