import '@thom/folio-ui/styles/globals.css'
import '@thom/folio-ui/styles/tailwind.css'

import { RouterProvider } from '@tanstack/react-router'
import { createContainer } from '@thom/folio-ui/app/container'
import { createFolioRouter } from '@thom/folio-ui/router'
import { Events } from '@wailsio/runtime'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ReviewsChanged, RunsChanged } from '../bindings/events'
import { Reviews, Runs } from '../bindings/folio/desktop/internal/adapters/bridge'
import { DockService } from '../bindings/github.com/wailsapp/wails/v3/pkg/services/dock'
import { KVStoreService } from '../bindings/github.com/wailsapp/wails/v3/pkg/services/kvstore'
import { createBadgeAdapter } from './badge-adapter'
import { createReadMarksAdapter } from './read-marks-adapter'
import { createReviewsAdapter } from './reviews-adapter'
import { createRunsAdapter } from './runs-adapter'

const runs = createRunsAdapter({
	list: () => Runs.List(),
	on: listener => Events.On(RunsChanged, event => listener(event.data)),
})

const reviews = createReviewsAdapter({
	list: () => Reviews.List(),
	on: listener => Events.On(ReviewsChanged, () => listener()),
})

const readMarks = createReadMarksAdapter({
	get: key => KVStoreService.Get(key),
	set: (key, value) => KVStoreService.Set(key, value),
})

const badge = createBadgeAdapter({
	set: label => DockService.SetBadge(label),
	remove: () => DockService.RemoveBadge(),
})

const router = createFolioRouter({ ...createContainer(), runs, reviews, readMarks, badge, historyControls: true })

const rootElement = document.getElementById('root')
if (!rootElement) {
	throw new Error('Root element #root not found')
}

createRoot(rootElement).render(
	<StrictMode>
		<RouterProvider router={router} />
	</StrictMode>,
)
