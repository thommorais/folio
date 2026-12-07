import type { LinksPort } from '@thom/desktop-core/ports/links'

const createFixtureLinks = (): LinksPort => ({
	onOpen: () => () => undefined,
})

export { createFixtureLinks }
