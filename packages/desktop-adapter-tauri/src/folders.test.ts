import { describe, expect, it, vi } from 'vitest'
import { createTauriFolderPicker, type OpenDialog } from './folders'

describe('createTauriFolderPicker', () => {
	it('asks for one folder and gives its path', async () => {
		const open = vi.fn<OpenDialog>(async () => '/Users/someone/notes')

		const path = await createTauriFolderPicker(open).pick()

		expect(path).toBe('/Users/someone/notes')
		expect(open).toHaveBeenCalledWith({ directory: true, multiple: false })
	})

	it('gives nothing when the dialog is cancelled', async () => {
		const path = await createTauriFolderPicker(async () => null).pick()

		expect(path).toBeUndefined()
	})

	it('gives nothing when the dialog fails', async () => {
		const path = await createTauriFolderPicker(async () => {
			throw new Error('dialog closed')
		}).pick()

		expect(path).toBeUndefined()
	})
})
