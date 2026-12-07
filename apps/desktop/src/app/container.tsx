import { invoke } from '@tauri-apps/api/core'
import { createFixtureChecks } from '@thom/adapter-desktop-fixtures/checks'
import { createDemoClock } from '@thom/adapter-desktop-fixtures/clock'
import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureInbox } from '@thom/adapter-desktop-fixtures/inbox'
import { createFixtureProjects } from '@thom/adapter-desktop-fixtures/projects'
import { createFixtureTickets } from '@thom/adapter-desktop-fixtures/tickets'
import { createFixtureAccount, createFixtureWorkspace } from '@thom/adapter-desktop-fixtures/workspace'
import { createTauriEntries } from '@thom/adapter-desktop-tauri/entries'
import { createTauriProjects } from '@thom/adapter-desktop-tauri/projects'
import { createTauriTickets } from '@thom/adapter-desktop-tauri/tickets'
import { createTauriWorkspace } from '@thom/adapter-desktop-tauri/workspace'
import type { ChecksPort } from '@thom/desktop-core/ports/checks'
import type { Clock } from '@thom/desktop-core/ports/clock'
import type { EntriesPort } from '@thom/desktop-core/ports/entries'
import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import type { ProjectsPort } from '@thom/desktop-core/ports/projects'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import type { AccountPort, WorkspacePort } from '@thom/desktop-core/ports/workspace'
import { createContext, type ParentProps, useContext } from 'solid-js'

type Container = {
	readonly account: AccountPort
	readonly checks: ChecksPort
	readonly clock: Clock
	readonly entries: EntriesPort
	readonly inbox: InboxPort
	readonly projects: ProjectsPort
	readonly tickets: TicketsPort
	readonly workspace: WorkspacePort
}

const insideTauri = (): boolean => '__TAURI_INTERNALS__' in window

const createFixtureContainer = (): Container => ({
	account: createFixtureAccount(),
	checks: createFixtureChecks(),
	clock: createDemoClock(),
	entries: createFixtureEntries(),
	inbox: createFixtureInbox(),
	projects: createFixtureProjects(),
	tickets: createFixtureTickets(),
	workspace: createFixtureWorkspace(),
})

const createTauriContainer = (): Container => ({
	...createFixtureContainer(),
	clock: { now: () => new Date() },
	entries: createTauriEntries(invoke),
	projects: createTauriProjects(invoke),
	tickets: createTauriTickets(invoke),
	workspace: createTauriWorkspace(invoke),
})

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
