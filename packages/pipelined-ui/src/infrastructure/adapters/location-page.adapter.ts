import type { PagePort } from '../../application/ports/page.port'

/**
 * Pages are identified by host and path together. A bare pathname would make
 * `/login` on stg. and app. the same page, so their pins would be shared.
 * Hash router paths identify separate screens; ordinary anchor links do not.
 * The port is injectable so the identity can be tested without navigating.
 */
const createLocationPageAdapter = (location: Location = window.location): PagePort => ({
	current: () => {
		const route = location.hash.startsWith('#/') || location.hash.startsWith('#!/') ? location.hash : ''
		return `${location.host.toLowerCase()}${location.pathname}${route}`
	},
})

export { createLocationPageAdapter }
