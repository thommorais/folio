import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createPollingWatcher } from '../src/shared/polling-watcher.ts'

const snapshot = { threads: [], docs: [] }

test('polls the current page and stops when disabled', async t => {
	t.mock.timers.enable({ apis: ['setTimeout'] })
	const pages: string[] = []
	let published = 0
	const watcher = createPollingWatcher(
		async page => {
			pages.push(page)
			return snapshot
		},
		() => {
			published++
		},
	)
	await watcher.watch('github.com/copilot')
	t.mock.timers.tick(5_000)
	await Promise.resolve()
	assert.deepEqual(pages, ['github.com/copilot'])
	assert.equal(published, 1)
	await watcher.unwatch()
	t.mock.timers.tick(10_000)
	assert.equal(pages.length, 1)
})

test('does not publish requests that complete after sign-out', async t => {
	t.mock.timers.enable({ apis: ['setTimeout'] })
	let complete = (_snapshot: typeof snapshot) => {}
	const pending = new Promise<typeof snapshot>(resolve => {
		complete = resolve
	})
	let published = false
	const watcher = createPollingWatcher(
		() => pending,
		() => {
			published = true
		},
	)
	await watcher.watch('github.com/copilot')
	t.mock.timers.tick(5_000)
	await watcher.unwatch()
	complete(snapshot)
	await Promise.resolve()
	assert.equal(published, false)
})

test('retries after a failed request without overlapping polls', async t => {
	t.mock.timers.enable({ apis: ['setTimeout'] })
	let calls = 0
	let published = 0
	const watcher = createPollingWatcher(
		async () => {
			calls++
			if (calls === 1) throw new Error('offline')
			return snapshot
		},
		() => {
			published++
		},
	)
	await watcher.watch('github.com/copilot')
	t.mock.timers.tick(5_000)
	await Promise.resolve()
	t.mock.timers.tick(5_000)
	await Promise.resolve()
	assert.equal(calls, 2)
	assert.equal(published, 1)
	await watcher.unwatch()
})

test('a new watch replaces an earlier watch even when both start together', async t => {
	t.mock.timers.enable({ apis: ['setTimeout'] })
	const pages: string[] = []
	const watcher = createPollingWatcher(
		async page => {
			pages.push(page)
			return snapshot
		},
		() => {},
	)
	await Promise.all([watcher.watch('first.example/'), watcher.watch('second.example/')])
	t.mock.timers.tick(5_000)
	await Promise.resolve()
	assert.deepEqual(pages, ['second.example/'])
	await watcher.unwatch()
})
