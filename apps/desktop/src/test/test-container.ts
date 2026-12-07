import { createFixedClock } from '@thom/adapter-desktop-fixtures/clock'
import { type Container, createFixtureContainer } from '_/app/container'

const createTestContainer = (overrides: Partial<Container> = {}): Container => ({
	...createFixtureContainer(),
	clock: createFixedClock(),
	...overrides,
})

export { createTestContainer }
