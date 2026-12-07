import { createFixedClock } from '@thom/adapter-desktop-fixtures/clock'
import { type Container, createFixtureContainer } from '_/app/container'

const createTestContainer = (overrides: Partial<Container> = {}): Container => {
	const container: Container = { ...createFixtureContainer(), clock: createFixedClock(), ...overrides }
	return Object.fromEntries(Object.entries(container).filter(([, port]) => port !== undefined)) as Container
}

const MARKDOWN_ONLY: Partial<Container> = { account: undefined, checks: undefined, inbox: undefined }

export { createTestContainer, MARKDOWN_ONLY }
