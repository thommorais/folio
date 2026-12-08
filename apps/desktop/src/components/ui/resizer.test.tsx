import { render } from '@solidjs/web'
import { flush } from 'solid-js'
import { afterEach, describe, expect, it } from 'vitest'
import { createPanelWidth, ResizeHandle } from './resizer'

const STORAGE_KEY = 'folio.panel.test'

let dispose: (() => void) | undefined

const mount = (edge: 'left' | 'right' = 'right', inset?: string) => {
	const panel = createPanelWidth({ key: 'test', min: 200, max: 400, ...(inset ? { inset } : {}) })
	dispose = render(
		() => (
			<div class='flex'>
				<aside class='w-62 shrink-0' style={panel.style()}>
					<ResizeHandle edge={edge} label='Resize panel' panel={panel} />
				</aside>
			</div>
		),
		document.body,
	)
	flush()
	return {
		handle: document.querySelector('[role="separator"]') as HTMLElement,
		aside: document.querySelector('aside') as HTMLElement,
	}
}

const pointer = (type: string, clientX = 0) =>
	new PointerEvent(type, { clientX, button: 0, bubbles: true, cancelable: true })

const drag = (handle: HTMLElement, from: number, to: number) => {
	handle.dispatchEvent(pointer('pointerdown', from))
	window.dispatchEvent(pointer('pointermove', to))
	window.dispatchEvent(pointer('pointerup', to))
	flush()
}

const press = (handle: HTMLElement, key: string) => {
	handle.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
	flush()
}

const stored = (width: number) => window.localStorage.setItem(STORAGE_KEY, String(width))

afterEach(() => {
	dispose?.()
	dispose = undefined
	document.body.innerHTML = ''
	window.localStorage.clear()
})

describe('resize handle', () => {
	it('keeps the CSS width until the user drags', () => {
		const { aside, handle } = mount()

		expect(aside.style.width).toBe('')
		expect(handle.getAttribute('aria-valuenow')).toBeNull()
	})

	it('restores a stored width and clamps it to the panel range', () => {
		stored(9000)
		const { aside, handle } = mount()

		expect(aside.style.width).toBe('400px')
		expect(handle.getAttribute('aria-valuenow')).toBe('400')
	})

	it('ignores a stored value that is not a number', () => {
		window.localStorage.setItem(STORAGE_KEY, 'wide')
		const { aside } = mount()

		expect(aside.style.width).toBe('')
	})

	it('resizes the panel while dragging and persists the result', () => {
		stored(300)
		const { aside, handle } = mount()

		drag(handle, 200, 240)

		expect(aside.style.width).toBe('340px')
		expect(handle.getAttribute('aria-valuenow')).toBe('340')
		expect(window.localStorage.getItem(STORAGE_KEY)).toBe('340')
	})

	it('leaves the CSS width alone when the border is only clicked', () => {
		const { aside, handle } = mount()

		handle.dispatchEvent(pointer('pointerdown', 200))
		window.dispatchEvent(pointer('pointerup', 200))
		flush()

		expect(aside.style.width).toBe('')
		expect(window.localStorage.getItem(STORAGE_KEY)).toBeNull()
	})

	it('stops at the panel bounds', () => {
		stored(300)
		const { aside, handle } = mount()

		drag(handle, 1000, 0)
		expect(aside.style.width).toBe('200px')
		expect(window.localStorage.getItem(STORAGE_KEY)).toBe('200')

		drag(handle, 0, 5000)
		expect(aside.style.width).toBe('400px')
		expect(window.localStorage.getItem(STORAGE_KEY)).toBe('400')
	})

	it('nudges with the keyboard and supports home and end', () => {
		stored(300)
		const { aside, handle } = mount()

		press(handle, 'ArrowRight')
		expect(aside.style.width).toBe('316px')

		press(handle, 'ArrowLeft')
		expect(aside.style.width).toBe('300px')

		press(handle, 'End')
		expect(aside.style.width).toBe('400px')

		press(handle, 'Home')
		expect(aside.style.width).toBe('200px')
	})

	it('moves inward when the panel sits to the right of the handle', () => {
		stored(300)
		const { aside, handle } = mount('left')

		press(handle, 'ArrowRight')
		expect(aside.style.width).toBe('284px')
	})

	it('follows the pointer in the other direction for a left edge', () => {
		stored(300)
		const { aside, handle } = mount('left')

		drag(handle, 300, 260)

		expect(aside.style.width).toBe('340px')
	})

	it('resets to the CSS width on double click', () => {
		stored(320)
		const { aside, handle } = mount()

		handle.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
		flush()

		expect(aside.style.width).toBe('')
		expect(window.localStorage.getItem(STORAGE_KEY)).toBeNull()
		expect(handle.getAttribute('aria-valuenow')).toBeNull()
	})

	it('adds the inset to a chosen width', () => {
		stored(300)
		const { aside } = mount('right', '--shell-inset')

		expect(aside.style.width).toBe('calc(300px + var(--shell-inset, 0px))')
	})

	it('leaves the inset out of the width it measures on the first drag', () => {
		const { aside, handle } = mount('right', '--shell-inset')
		aside.style.setProperty('--shell-inset', '116px')
		aside.getBoundingClientRect = () => ({ width: 436 }) as DOMRect

		drag(handle, 200, 220)

		expect(window.localStorage.getItem(STORAGE_KEY)).toBe('340')
		expect(aside.style.width).toBe('calc(340px + var(--shell-inset, 0px))')
	})

	it('describes the panel bounds to assistive technology', () => {
		const { handle } = mount()

		expect(handle.getAttribute('aria-orientation')).toBe('vertical')
		expect(handle.getAttribute('aria-valuemin')).toBe('200')
		expect(handle.getAttribute('aria-valuemax')).toBe('400')
		expect(handle.getAttribute('tabindex')).toBe('0')
	})
})
