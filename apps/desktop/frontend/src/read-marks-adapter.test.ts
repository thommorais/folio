import { describe, expect, it, vi } from 'vitest'
import { createReadMarksAdapter } from './read-marks-adapter'

const storeOf = (value: unknown) => ({
	get: vi.fn(async (_key: string) => value),
	set: vi.fn(async (_key: string, _value: unknown) => {}),
})

describe('createReadMarksAdapter', () => {
	it('loads no marks from an empty store', async () => {
		const marks = createReadMarksAdapter(storeOf(null))

		expect(await marks.load()).toEqual({ success: true, value: {} })
	})

	it('loads the stored marks and drops values that are not dates', async () => {
		const store = storeOf({ 'run:r1': '2026-12-01T10:00:00.000Z', 'run:r2': 3 })

		const result = await createReadMarksAdapter(store).load()

		expect(store.get).toHaveBeenCalledWith('needsYou.read')
		expect(result).toEqual({ success: true, value: { 'run:r1': '2026-12-01T10:00:00.000Z' } })
	})

	it('saves the marks under one key', async () => {
		const store = storeOf(null)

		const result = await createReadMarksAdapter(store).save({ 'run:r1': '2026-12-01T10:00:00.000Z' })

		expect(result.success).toBe(true)
		expect(store.set).toHaveBeenCalledWith('needsYou.read', { 'run:r1': '2026-12-01T10:00:00.000Z' })
	})

	it('fails with the store error', async () => {
		const store = { get: async () => Promise.reject(new Error('disk full')), set: async () => Promise.reject(new Error('disk full')) }

		expect(await createReadMarksAdapter(store).load()).toMatchObject({ success: false, error: { message: 'disk full' } })
		expect(await createReadMarksAdapter(store).save({})).toMatchObject({ success: false, error: { message: 'disk full' } })
	})
})
