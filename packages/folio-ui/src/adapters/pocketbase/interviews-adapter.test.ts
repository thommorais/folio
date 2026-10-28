import { afterEach, describe, expect, it, vi } from 'vitest'

const send = vi.fn()

vi.mock('./client', () => ({
	getPocketBaseClient: () => ({ send }),
}))

const { createInterviewsAdapter } = await import('./interviews-adapter')

describe('interviews adapter', () => {
	afterEach(() => {
		vi.resetAllMocks()
	})

	it('reports a failed send with the message the server sent', async () => {
		send.mockRejectedValueOnce(Object.assign(new Error('Request failed.'), { response: { message: 'The interview is finished.' } }))

		const result = await createInterviewsAdapter().send('i1', [])

		expect(result).toMatchObject({ success: false, error: { message: 'Could not send: The interview is finished.' } })
	})

	it('falls back to the error text when the server sent no message', async () => {
		send.mockRejectedValueOnce(new Error('Network down.'))

		const result = await createInterviewsAdapter().send('i1', [])

		expect(result).toMatchObject({ success: false, error: { message: 'Could not send: Network down.' } })
	})
})
