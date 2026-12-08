import { DEMO_PROJECTS } from '@thom/adapter-desktop-fixtures/projects'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { createContainer } from './container'

const invoke = vi.hoisted(() => vi.fn())

vi.mock('@tauri-apps/api/core', () => ({ invoke }))

afterEach(() => {
	Reflect.deleteProperty(window, '__TAURI_INTERNALS__')
	invoke.mockReset()
})

describe('createContainer', () => {
	it('serves every port from fixtures in a plain browser', async () => {
		const projects = await createContainer().projects.list()

		expect(projects).toEqual({ success: true, data: DEMO_PROJECTS })
		expect(invoke).not.toHaveBeenCalled()
	})

	it('asks the Tauri backend for projects inside Tauri', async () => {
		Reflect.set(window, '__TAURI_INTERNALS__', {})
		invoke.mockResolvedValue([])

		const projects = await createContainer().projects.list()

		expect(invoke.mock.calls.map(([command]) => command)).toEqual(['list_projects'])
		expect(projects).toEqual({ success: true, data: [] })
	})

	it('derives the inbox from workspace records inside Tauri', () => {
		Reflect.set(window, '__TAURI_INTERNALS__', {})

		const container = createContainer()

		expect(container.inbox).toBeDefined()
		expect(container.checks).toBeDefined()
		expect(container.account).toBeUndefined()
	})

	it('offers a folder picker only inside Tauri', () => {
		expect(createContainer().folders).toBeUndefined()

		Reflect.set(window, '__TAURI_INTERNALS__', {})

		expect(createContainer().folders).toBeDefined()
	})
})
