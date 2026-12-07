import { invoke } from '@tauri-apps/api/core'
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link'
import { open } from '@tauri-apps/plugin-dialog'
import { createFixtureChecks } from '@thom/adapter-desktop-fixtures/checks'
import { createDemoClock } from '@thom/adapter-desktop-fixtures/clock'
import { createFixtureEntries } from '@thom/adapter-desktop-fixtures/entries'
import { createFixtureInbox } from '@thom/adapter-desktop-fixtures/inbox'
import { createFixtureLinks } from '@thom/adapter-desktop-fixtures/links'
import { createFixtureProjects } from '@thom/adapter-desktop-fixtures/projects'
import { createFixtureTickets } from '@thom/adapter-desktop-fixtures/tickets'
import { createFixtureAccount, createFixtureWorkspace } from '@thom/adapter-desktop-fixtures/workspace'
import { createTauriEntries } from '@thom/adapter-desktop-tauri/entries'
import { createTauriFolderPicker } from '@thom/adapter-desktop-tauri/folders'
import { createTauriLinks } from '@thom/adapter-desktop-tauri/links'
import { createTauriProjects } from '@thom/adapter-desktop-tauri/projects'
import { createTauriTickets } from '@thom/adapter-desktop-tauri/tickets'
import { createTauriWorkspace } from '@thom/adapter-desktop-tauri/workspace'
import type { ChecksPort } from '@thom/desktop-core/ports/checks'
import type { Clock } from '@thom/desktop-core/ports/clock'
import type { EntriesPort } from '@thom/desktop-core/ports/entries'
import type { FolderPickerPort } from '@thom/desktop-core/ports/folders'
import type { InboxPort } from '@thom/desktop-core/ports/inbox'
import type { LinksPort } from '@thom/desktop-core/ports/links'
import type { ProjectsPort } from '@thom/desktop-core/ports/projects'
import type { TicketsPort } from '@thom/desktop-core/ports/tickets'
import type { AccountPort, WorkspacePort } from '@thom/desktop-core/ports/workspace'
import { createContext, type ParentProps, useContext } from 'solid-js'

type Container = {
	readonly account?: AccountPort
	readonly checks?: ChecksPort
	readonly clock: Clock
	readonly entries: EntriesPort
	readonly folders?: FolderPickerPort
	readonly inbox?: InboxPort
	readonly links: LinksPort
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
	links: createFixtureLinks(),
	projects: createFixtureProjects(),
	tickets: createFixtureTickets(),
	workspace: createFixtureWorkspace(),
})

const createTauriContainer = (): Container => ({
	clock: { now: () => new Date() },
	entries: createTauriEntries(invoke),
	folders: createTauriFolderPicker(options => open(options)),
	links: createTauriLinks({ getCurrent, onOpenUrl }),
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
