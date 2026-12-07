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

	it('keeps the inbox on fixtures inside Tauri until the backend serves it', async () => {
		Reflect.set(window, '__TAURI_INTERNALS__', {})

		const inbox = await createContainer().inbox.list()

		expect(inbox.success).toBe(true)
		expect(invoke).not.toHaveBeenCalled()
	})
})
