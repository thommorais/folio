import { createContext, useContext, useMemo } from 'react'
import { createInterviewSessionAdapter } from '_/adapters/browser/interview-session-adapter'
import { createLastProject } from '_/adapters/browser/last-project'
import { createListMemory } from '_/adapters/browser/list-memory'
import { createPageVisibilityAdapter } from '_/adapters/browser/page-visibility-adapter'
import { createThemeAdapter } from '_/adapters/browser/theme-adapter'
import { createSharesAdapter } from '_/adapters/http/shares-adapter'
import { createAuthAdapter } from '_/adapters/pocketbase/auth-adapter'
import { createClientsAdapter } from '_/adapters/pocketbase/clients-adapter'
import { createClientsLive } from '_/adapters/pocketbase/clients-live'
import { getPocketBaseClient } from '_/adapters/pocketbase/client'
import { createConnectionAdapter } from '_/adapters/pocketbase/connection-adapter'
import { createDomainsAdapter } from '_/adapters/pocketbase/domains-adapter'
import { createDomainsLive } from '_/adapters/pocketbase/domains-live'
import { createEntriesAdapter } from '_/adapters/pocketbase/entries-adapter'
import { createEntrySignal } from '_/adapters/pocketbase/entries-live'
import { createInterviewsAdapter } from '_/adapters/pocketbase/interviews-adapter'
import { createInterviewSignal } from '_/adapters/pocketbase/interviews-live'
import { createIssuesAdapter } from '_/adapters/pocketbase/issues-adapter'
import { createIssueSignals } from '_/adapters/pocketbase/issues-live'
import { createKnowledgeAdapter } from '_/adapters/pocketbase/knowledge-adapter'
import { createKnowledgeLives } from '_/adapters/pocketbase/knowledge-live'
import { createPlansAdapter } from '_/adapters/pocketbase/plans-adapter'
import { createPlansLive } from '_/adapters/pocketbase/plans-live'
import { createProjectsAdapter } from '_/adapters/pocketbase/projects-adapter'
import { createProjectsLive } from '_/adapters/pocketbase/projects-live'
import { createSearchAdapter } from '_/adapters/pocketbase/search-adapter'
import { createShareLinksAdapter } from '_/adapters/pocketbase/share-links-adapter'
import type { AuthPort } from '_/core/ports/auth'
import type { Client } from '_/core/domain/client'
import type { Domain } from '_/core/domain/domain'
import type { Plan } from '_/core/domain/plan'
import type { Project } from '_/core/domain/project'
import type { ClientFilter, ClientsPort } from '_/core/ports/clients'
import type { ConnectionPort } from '_/core/ports/connection'
import type { DomainFilter, DomainsPort } from '_/core/ports/domains'
import type { EntriesPort, EntryQuery } from '_/core/ports/entries'
import type { InterviewSessionPort } from '_/core/ports/interview-session'
import type { InterviewsPort } from '_/core/ports/interviews'
import type { IssueSignals, IssuesPort } from '_/core/ports/issues'
import type { KnowledgeLives, KnowledgePort } from '_/core/ports/knowledge'
import type { LastProjectPort } from '_/core/ports/last-project'
import type { ListMemoryPort } from '_/core/ports/list-memory'
import type { ChangeSignal, Live, Signal } from '_/core/ports/live'
import type { PageVisibilityPort } from '_/core/ports/page-visibility'
import type { PlanQuery, PlansPort } from '_/core/ports/plans'
import type { ProjectFilter, ProjectsPort } from '_/core/ports/projects'
import type { SearchPort } from '_/core/ports/search'
import type { ShareLinksPort } from '_/core/ports/share-links'
import type { SharesPort } from '_/core/ports/shares'
import type { ThemePort } from '_/core/ports/theme'

type Container = {
	readonly auth: AuthPort
	readonly clients: ClientsPort
	readonly connection: ConnectionPort
	readonly domains: DomainsPort
	readonly entries: EntriesPort
	readonly interviewSession: InterviewSessionPort
	readonly interviews: InterviewsPort
	readonly issues: IssuesPort
	readonly knowledge: KnowledgePort
	readonly lastProject: LastProjectPort
	readonly listMemory: ListMemoryPort
	readonly live: {
		readonly clients: Live<Client, ClientFilter>
		readonly domains: Live<Domain, DomainFilter>
		readonly plans: Live<Plan, PlanQuery>
		readonly entries: ChangeSignal<EntryQuery>
		readonly issues: IssueSignals
		readonly interviews: Signal<string>
		readonly knowledge: KnowledgeLives
		readonly projects: Live<Project, ProjectFilter>
	}
	readonly pageVisibility: PageVisibilityPort
	readonly plans: PlansPort
	readonly projects: ProjectsPort
	readonly search: SearchPort
	readonly shareLinks: ShareLinksPort
	readonly shares: SharesPort
	readonly theme: ThemePort
}

const createContainer = (): Container => {
	const connection = createConnectionAdapter()
	const realtime = { client: getPocketBaseClient(), connection }

	return {
		auth: createAuthAdapter(),
		clients: createClientsAdapter(),
		connection,
		domains: createDomainsAdapter(),
		entries: createEntriesAdapter(),
		interviewSession: createInterviewSessionAdapter(),
		interviews: createInterviewsAdapter(),
		issues: createIssuesAdapter(),
		knowledge: createKnowledgeAdapter(),
		lastProject: createLastProject(),
		listMemory: createListMemory(),
		live: {
			clients: createClientsLive(realtime),
			domains: createDomainsLive(realtime),
			entries: createEntrySignal(realtime),
			issues: createIssueSignals(realtime),
			interviews: createInterviewSignal(realtime),
			knowledge: createKnowledgeLives(realtime),
			plans: createPlansLive(realtime),
			projects: createProjectsLive(realtime),
		},
		pageVisibility: createPageVisibilityAdapter(),
		plans: createPlansAdapter(),
		projects: createProjectsAdapter(),
		search: createSearchAdapter(),
		shareLinks: createShareLinksAdapter(),
		shares: createSharesAdapter(),
		theme: createThemeAdapter(),
	}
}

const ContainerContext = createContext<Container | undefined>(undefined)

type ProviderProps = {
	readonly container?: Container
	readonly children: React.ReactNode
}

const ContainerProvider = ({ container, children }: ProviderProps) => {
	const value = useMemo(() => container ?? createContainer(), [container])

	return <ContainerContext.Provider value={value}>{children}</ContainerContext.Provider>
}

const useContainer = (): Container => {
	const container = useContext(ContainerContext)

	if (!container) {
		throw new Error('useContainer must be used inside a ContainerProvider')
	}

	return container
}

export { ContainerProvider, createContainer, useContainer }
export type { Container }
