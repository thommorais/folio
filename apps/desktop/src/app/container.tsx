import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link'
import { open } from '@tauri-apps/plugin-dialog'
import { createFixtureChecks } from '@thom/adapter-desktop-fixtures/checks'
import { createDemoClock } from '@thom/adapter-desktop-fixtures/clock'
import { createFixtureDecisions } from '@thom/adapter-desktop-fixtures/decisions'
import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureEvents } from '@thom/adapter-desktop-fixtures/events'
import { createFixtureFeedback } from '@thom/adapter-desktop-fixtures/feedback'
import { createTauriFlags } from '@thom/adapter-desktop-tauri/flags'
import { createFixtureInbox } from '@thom/adapter-desktop-fixtures/inbox'
import { createFixtureInterviews } from '@thom/adapter-desktop-fixtures/interviews'
import { createFixtureKnowledge } from '@thom/adapter-desktop-fixtures/knowledge'
import { createFixtureLinks } from '@thom/adapter-desktop-fixtures/links'
import { createFixturePlans } from '@thom/adapter-desktop-fixtures/plans'
import { createFixtureProjects } from '@thom/adapter-desktop-fixtures/projects'
import { createFixtureSearch } from '@thom/adapter-desktop-fixtures/search'
import { createFixtureSessions } from '@thom/adapter-desktop-fixtures/sessions'
import { createFixtureSync } from '@thom/adapter-desktop-fixtures/sync'
import { createFixtureTickets } from '@thom/adapter-desktop-fixtures/tickets'
import { createFixtureAccount, createFixtureWorkspace } from '@thom/adapter-desktop-fixtures/workspace'
import { createTauriChecks } from '@thom/adapter-desktop-tauri/checks'
import { createTauriDecisions } from '@thom/adapter-desktop-tauri/decisions'
import { createTauriEntries } from '@thom/adapter-desktop-tauri/entries'
import { createTauriEvents } from '@thom/adapter-desktop-tauri/events'
import { createTauriFeedback } from '@thom/adapter-desktop-tauri/feedback'
import { createTauriFolderPicker } from '@thom/adapter-desktop-tauri/folders'
import { createTauriInterviews } from '@thom/adapter-desktop-tauri/interviews'
import { createTauriKnowledge } from '@thom/adapter-desktop-tauri/knowledge'
import { createTauriLinks } from '@thom/adapter-desktop-tauri/links'
import { createTauriPlans } from '@thom/adapter-desktop-tauri/plans'
import { createTauriProjects } from '@thom/adapter-desktop-tauri/projects'
import { createTauriSearch } from '@thom/adapter-desktop-tauri/search'
import { createTauriSessions } from '@thom/adapter-desktop-tauri/sessions'
import { createTauriSync } from '@thom/adapter-desktop-tauri/sync'
import { createTauriTickets } from '@thom/adapter-desktop-tauri/tickets'
import { createTauriWorkspace } from '@thom/adapter-desktop-tauri/workspace'
import type { ChecksPort } from '@thom/desktop-core/ports/checks'
import type { Clock } from '@thom/desktop-core/ports/clock'
import type { DecisionsPort } from '@thom/desktop-core/ports/decisions'
import type { EntriesPort } from '@thom/desktop-core/ports/entries'
import type { EventsPort } from '@thom/desktop-core/ports/events'
import type { FeedbackPort } from '@thom/desktop-core/ports/feedback'
import type { FolderPickerPort } from '@thom/desktop-core/ports/folders'
import type { InboxPort, InboxReadPort } from '@thom/desktop-core/ports/inbox'
import type { InterviewsPort } from '@thom/desktop-core/ports/interviews'
import type { KnowledgePort } from '@thom/desktop-core/ports/knowledge'
import type { LinksPort } from '@thom/desktop-core/ports/links'
import type { PlansPort } from '@thom/desktop-core/ports/plans'
import type { ProjectsPort } from '@thom/desktop-core/ports/projects'
import type { SearchPort } from '@thom/desktop-core/ports/search'
import type { SessionsPort } from '@thom/desktop-core/ports/sessions'
import type { SyncPort } from '@thom/desktop-core/ports/sync'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import type { AccountPort, WorkspacePort } from '@thom/desktop-core/ports/workspace'
import { createContext, type ParentProps, useContext } from 'solid-js'
import { inboxReadStorage } from './inbox-storage'
import { createDerivedInbox } from './inbox'

type Container = {
	readonly account?: AccountPort
	readonly checks?: ChecksPort
	readonly clock: Clock
	readonly decisions: DecisionsPort
	readonly entries: EntriesPort
	readonly events: EventsPort
	readonly feedback: FeedbackPort
	readonly folders?: FolderPickerPort
	readonly inboxRead: InboxReadPort
	readonly inbox?: InboxPort
	readonly interviews: InterviewsPort
	readonly knowledge: KnowledgePort
	readonly links: LinksPort
	readonly plans: PlansPort
	readonly projects: ProjectsPort
	readonly search: SearchPort
	readonly sessions: SessionsPort
	readonly sync: SyncPort
	readonly tickets: TicketsPort
	readonly workspace: WorkspacePort
}

const insideTauri = (): boolean => '__TAURI_INTERNALS__' in window

const createFixtureContainer = (): Container => ({
	account: createFixtureAccount(),
	checks: createFixtureChecks(),
	clock: createDemoClock(),
	decisions: createFixtureDecisions(),
	entries: createFixtureEntries(),
	events: createFixtureEvents(),
	feedback: createFixtureFeedback(),
	inbox: createFixtureInbox(),
	inboxRead: inboxReadStorage,
	interviews: createFixtureInterviews(),
	knowledge: createFixtureKnowledge(),
	links: createFixtureLinks(),
	plans: createFixturePlans(),
	projects: createFixtureProjects(),
	search: createFixtureSearch(),
	sessions: createFixtureSessions(),
	sync: createFixtureSync(),
	tickets: createFixtureTickets(),
	workspace: createFixtureWorkspace(),
})

const createTauriContainer = (): Container => {
	const projects = createTauriProjects(invoke)
	const tickets = createTauriTickets(invoke)
	const entries = createTauriEntries(invoke)
	const feedback = createTauriFeedback(invoke)
	const interviews = createTauriInterviews(invoke)

	return {
		checks: createTauriChecks(invoke, listen),
		clock: { now: () => new Date() },
		decisions: createTauriDecisions(invoke),
		entries,
		events: createTauriEvents(invoke),
		feedback,
		folders: createTauriFolderPicker(options => open(options)),
		inboxRead: inboxReadStorage,
		inbox: createDerivedInbox({
			projects,
			tickets,
			entries,
			feedback,
			interviews,
			flags: createTauriFlags(invoke),
		}),
		interviews,
		knowledge: createTauriKnowledge(invoke),
		links: createTauriLinks({ getCurrent, onOpenUrl }),
		plans: createTauriPlans(invoke),
		projects,
		search: createTauriSearch(invoke),
		sessions: createTauriSessions(invoke),
		sync: createTauriSync(invoke),
		tickets,
		workspace: createTauriWorkspace(invoke),
	}
}

const createContainer = (): Container => (insideTauri() ? createTauriContainer() : createFixtureContainer())

const ContainerContext = createContext<Container>()

type ContainerProviderProps = ParentProps<{
	readonly container?: Container
}>

const ContainerProvider = (props: ContainerProviderProps) => (
	<ContainerContext value={props.container ?? createContainer()}>{props.children}</ContainerContext>
)

const useContainer = (): Container => useContext(ContainerContext)

export { ContainerProvider, createContainer, createFixtureContainer, useContainer }
export type { Container }
