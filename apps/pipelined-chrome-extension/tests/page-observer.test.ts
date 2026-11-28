import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createPageObserver } from '../src/shared/page-observer.ts'

test('switches pages immediately when the hash router navigates and ignores unchanged page IDs', t => {
	t.mock.timers.enable({ apis: ['setInterval'] })
	const target = new EventTarget()
	let page = '127.0.0.1:8090/_/#/collections'
	const seen: string[] = []
	const observer = createPageObserver(
		() => page,
		() => seen.push(page),
		target,
	)
	observer.attach()
	page = '127.0.0.1:8090/_/#/logs'
	target.dispatchEvent(new Event('hashchange'))
	target.dispatchEvent(new Event('hashchange'))
	assert.deepEqual(seen, ['127.0.0.1:8090/_/#/logs'])
	observer.detach()
	page = '127.0.0.1:8090/_/#/settings'
	target.dispatchEvent(new Event('hashchange'))
	t.mock.timers.tick(1_000)
	assert.equal(seen.length, 1)
})

test('detects history navigation without a page reload and supports browser back', t => {
	t.mock.timers.enable({ apis: ['setInterval'] })
	const target = new EventTarget()
	let page = 'example.com/first'
	const seen: string[] = []
	const observer = createPageObserver(
		() => page,
		() => seen.push(page),
		target,
	)
	observer.attach()
	page = 'example.com/second'
	t.mock.timers.tick(500)
	page = 'example.com/first'
	target.dispatchEvent(new Event('popstate'))
	assert.deepEqual(seen, ['example.com/second', 'example.com/first'])
	observer.detach()
})

test('allows the widget to detach and reattach during a route change', t => {
	t.mock.timers.enable({ apis: ['setInterval'] })
	const target = new EventTarget()
	let page = 'example.com/#/first'
	let changes = 0
	const observer = createPageObserver(
		() => page,
		() => {
			changes++
			observer.detach()
			observer.attach()
		},
		target,
	)
	observer.attach()
	page = 'example.com/#/second'
	target.dispatchEvent(new Event('hashchange'))
	t.mock.timers.tick(1_000)
	assert.equal(changes, 1)
	observer.detach()
})
