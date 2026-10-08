import { describe, expect, it } from 'vitest'
import { failure, flatMap, map, success, tryCatch } from './try-catch'

describe('tryCatch', () => {
	it('returns the data of a promise that resolves', async () => {
		expect(await tryCatch(Promise.resolve(7))).toEqual({ data: 7, error: null, isSuccess: true })
	})

	it('keeps the thrown message and reads the status off the error', async () => {
		const thrown = Object.assign(new Error('nope'), { status: 404 })

		const result = await tryCatch(Promise.reject(thrown))

		expect(result.isSuccess).toBe(false)
		expect(result.error).toMatchObject({ code: 404, message: 'nope', originalError: thrown })
	})

	it('reads the status off a response when the error has none of its own', async () => {
		const thrown = Object.assign(new Error('bad'), { response: { status: 403 } })

		expect((await tryCatch(Promise.reject(thrown))).error).toMatchObject({ code: 403 })
	})

	it('falls back to a 500 for an error without a status', async () => {
		expect((await tryCatch(Promise.reject(new Error('boom')))).error).toMatchObject({ code: 500, message: 'boom' })
	})

	it('names a bare value as an internal server error', async () => {
		const result = await tryCatch(Promise.reject('plain'))

		expect(result.error).toMatchObject({ code: 500, message: 'Internal Server Error', originalError: 'plain' })
	})
})

describe('failure', () => {
	it('fills the code and message of an error-shaped object without touching the one it was given', () => {
		const given = { message: '', originalError: { status: 429 } }

		const result = failure(given)

		expect(result.error).toMatchObject({ code: 429, message: 'Too Many Requests' })
		expect(given).toEqual({ message: '', originalError: { status: 429 } })
	})

	it('keeps a code the object already has', () => {
		expect(failure({ code: 418, message: 'teapot' }).error).toMatchObject({ code: 418, message: 'teapot' })
	})
})

describe('map and flatMap', () => {
	it('maps a success and leaves a failure alone', () => {
		expect(map(success(2), value => value * 2)).toEqual(success(4))

		const failed = failure(new Error('x'))
		expect(map(failed, () => 1).isSuccess).toBe(false)
	})

	it('chains a success into the next result', () => {
		expect(flatMap(success(2), value => success(value + 1))).toEqual(success(3))
	})
})
