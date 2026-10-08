import { cleanup, render } from '@testing-library/react'
import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Outlet,
	RouterProvider,
} from '@tanstack/react-router'
import { ContainerProvider, type Container } from '_/app/container'
import type { Entry } from '_/core/domain/entry'
import type { Issue } from '_/core/domain/issue'
import type { EntryFilter } from '_/core/ports/entries'
import type { IssueFilter } from '_/core/ports/issues'
import { err, ok } from '_/lib/result'
import { afterEach } from 'vitest'
import { liveOf } from './live'
import { signalOf } from './signal'

afterEach(cleanup)

type Records = {
	readonly issues?: readonly Issue[]
	readonly entries?: readonly Entry[]
}

const unsubscribed = async () => ok(async () => {})

const issuesMatching = (issues: readonly Issue[], filter: IssueFilter = {}) =>
	issues.filter(
		issue =>
			(filter.kind === undefined || issue.kind === filter.kind) &&
			(filter.planId === undefined || issue.planId === filter.planId) &&
			(filter.parentId === undefined || issue.parentId === filter.parentId),
	)

const entriesMatching = (entries: readonly Entry[], filter: EntryFilter = {}) =>
	entries.filter(
		entry =>
			(filter.kind === undefined || entry.kind === filter.kind) &&
			(filter.kinds === undefined || filter.kinds.includes(entry.kind)) &&
			(filter.issueId === undefined || entry.issueId === filter.issueId),
	)

const containerOf = ({ issues = [], entries = [] }: Records): Container =>
	({
		connection: { onReconnect: () => () => {} },
		issues: {
			list: async (_project: string, filter?: IssueFilter) => ok(issuesMatching(issues, filter)),
			getById: async (_project: string, id: string) => {
				const found = issues.find(issue => issue.id === id)

				return found ? ok(found) : err(new Error(`no issue ${id}`))
			},
			subscribeToList: unsubscribed,
			subscribeToRecord: unsubscribed,
		},
		entries: {
			list: async (_project: string, filter?: EntryFilter) => ok(entriesMatching(entries, filter)),
			subscribeToList: unsubscribed,
		},
		live: {
			plans: liveOf([]),
			issues: { issues: signalOf().signal, links: signalOf().signal },
			entries: signalOf().signal,
		},
	}) as unknown as Container

export const renderPage = (ui: React.ReactNode, records: Records = {}) => {
	const root = createRootRoute({ component: Outlet })
	const page = createRoute({ getParentRoute: () => root, path: '/$client/$domain/$slug', component: () => ui })
	const router = createRouter({
		routeTree: root.addChildren([page]),
		history: createMemoryHistory({ initialEntries: ['/acme/web/folio'] }),
	})

	return render(
		<ContainerProvider container={containerOf(records)}>
			<RouterProvider router={router} />
		</ContainerProvider>,
	)
}
