import { toast } from '@journ/bloom-solid/toast'
import { memoryHistory } from '@solidjs/router'
import { render } from '@solidjs/web'
import { flush } from 'solid-js'
import { IntlayerProvider } from 'solid-intlayer'
import { afterEach, expect, vi } from 'vitest'
import { type Container, ContainerProvider } from '_/app/container'
import { createDesktopRouter } from '_/router'
import { createTestContainer } from './test-container'

let dispose: (() => void) | undefined
let diagnostics: unknown[] = []

const useAppTests = () => {
	afterEach(() => {
		dispose?.()
		dispose = undefined
		toast.dismiss()
		document.body.innerHTML = ''
		document.documentElement.className = ''
		window.localStorage.clear()
		const logged = diagnostics
		diagnostics = []
		expect(logged).toEqual([])
	})
}

const settle = async () => {
	for (let round = 0; round < 5; round++) {
		flush()
		await new Promise(resolve => setTimeout(resolve, 0))
	}
	flush()
}

const mountApp = async (path: string, overrides: Partial<Container> = {}) => {
	vi.spyOn(console, 'error').mockImplementation((...args) => diagnostics.push(args))
	vi.spyOn(console, 'warn').mockImplementation((...args) => diagnostics.push(args))
	const container = createTestContainer(overrides)
	const history = memoryHistory(path)
	const Router = createDesktopRouter({ history })
	dispose = render(
		() => (
			<IntlayerProvider locale='en'>
				<ContainerProvider container={container}>
					<Router>{props => props.children}</Router>
				</ContainerProvider>
			</IntlayerProvider>
		),
		document.body,
	)
	await settle()
	return { container, history }
}

const text = (element: Element | null | undefined) =>
	(element?.textContent ?? '').replace(/\s+/g, ' ').trim()

const heading = () => text(document.querySelector('main h1'))

const named = <T extends HTMLElement = HTMLElement>(name: string, root: ParentNode = document) =>
	[...root.querySelectorAll<T>('a, button')].find(
		element => element.getAttribute('aria-label') === name || text(element).trim() === name,
	)

const linkTo = (href: string, root: ParentNode = document) =>
	root.querySelector<HTMLAnchorElement>(`a[href="${href}"]`)

const click = async (element: HTMLElement | null | undefined) => {
	if (!element) throw new Error('element not found')
	element.click()
	await settle()
}

const press = async (key: string, target: EventTarget = window) => {
	target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }))
	await settle()
}

const type = async (input: HTMLInputElement | HTMLTextAreaElement | null, value: string) => {
	if (!input) throw new Error('input not found')
	input.value = value
	input.dispatchEvent(new InputEvent('input', { bubbles: true }))
	await settle()
}

const alert = () => document.querySelector('[role="alert"]')

export { alert, click, heading, linkTo, mountApp, named, press, settle, text, type, useAppTests }
