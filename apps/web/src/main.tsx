import './styles/globals.css'
import './styles/tailwind.css'

import { createRouter, RouterProvider } from '@tanstack/react-router'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { routeTree } from './routeTree.gen'
import { createContainer } from './app/container'
import { isRememberedList, rememberFilters } from './routing/list-filters'
import { stringifySearch } from './routing/stringify-search'

const container = createContainer()

const router = createRouter({ routeTree, context: { container }, stringifySearch })

router.subscribe('onResolved', () => {
	const leaf = router.state.matches.at(-1)
	if (leaf && isRememberedList(leaf.routeId))
		rememberFilters(container.listMemory, leaf.routeId, leaf.search as Record<string, unknown>)
})

declare module '@tanstack/react-router' {
	interface Register {
		router: typeof router
	}
}

const rootElement = document.getElementById('root')
if (!rootElement) {
	throw new Error('Root element #root not found')
}

createRoot(rootElement).render(
	<StrictMode>
		<RouterProvider router={router} />
	</StrictMode>,
)
