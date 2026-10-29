import { html, LitElement } from 'lit'
import type { AnchorPort } from '../application/ports/anchor.port'
import type { AuthPort } from '../application/ports/auth.port'
import type { DirectoryPort } from '../application/ports/directory.port'
import type { SyncPort, SyncSnapshot } from '../application/ports/sync.port'
import type { WidgetStateManager } from '../application/use-cases/widget-state.manager'
import { createWidgetStateManager } from '../application/use-cases/widget-state.manager'
import type { Doc } from '../domain/entities/doc.entity'
import type { Thread } from '../domain/entities/thread.entity'
import { validateCredentials } from '../domain/services/auth.service'
import type { AuthSession } from '../domain/value-objects/auth-session.vo'
import {
	authenticate,
	createInitialAuthSession,
	isAuthenticated,
	setAuthError,
	setAuthPending,
	signOut,
} from '../domain/value-objects/auth-session.vo'
import type { AuthorId } from '../domain/value-objects/author.vo'
import { resolveAuthorId } from '../domain/value-objects/author.vo'
import type { WidgetPosition } from '../domain/value-objects/preferences.vo'
import { parsePosition } from '../domain/value-objects/preferences.vo'
import type { WidgetUser } from '../domain/value-objects/user.vo'
import type { WidgetState } from '../domain/value-objects/widget-state.vo'
import { createCryptoIdAdapter } from '../infrastructure/adapters/crypto-id.adapter'
import { createLocalStorageAdapter } from '../infrastructure/adapters/local-storage.adapter'
import { createLocationPageAdapter } from '../infrastructure/adapters/location-page.adapter'
import { createStubAuthAdapter } from '../infrastructure/adapters/stub-auth.adapter'
import { createSystemClockAdapter } from '../infrastructure/adapters/system-clock.adapter'
import { createXPathAnchorAdapter } from '../infrastructure/adapters/xpath-anchor.adapter'
import { LOGIN_FORM_ID } from '../infrastructure/ui/renderers/login.renderer'
import type { LocatedDoc, LocatedThread } from '../infrastructure/ui/renderers/pin.renderer'
import { createWidgetRenderer } from '../infrastructure/ui/renderers/widget.renderer'
import type { ClickHandler } from './event-handlers/click.handler'
import { createClickHandler } from './event-handlers/click.handler'
import type { ComposerEnterHandler } from './event-handlers/composer-enter.handler'
import { createComposerEnterHandler } from './event-handlers/composer-enter.handler'
import type { FormSubmitHandler } from './event-handlers/form-submit.handler'
import { createFormSubmitHandler } from './event-handlers/form-submit.handler'
import type { MenuKeydownHandler } from './event-handlers/menu-keydown.handler'
import { createMenuKeydownHandler } from './event-handlers/menu-keydown.handler'
import type { PinDragHandler } from './event-handlers/pin-drag.handler'
import { createPinDragHandler } from './event-handlers/pin-drag.handler'
import type { SubmitHandler } from './event-handlers/submit.handler'
import { createSubmitHandler } from './event-handlers/submit.handler'
import type { ThreadListKeydownHandler } from './event-handlers/thread-list-keydown.handler'
import { createThreadListKeydownHandler } from './event-handlers/thread-list-keydown.handler'
import { createComponentLifecycle } from './lifecycle/component-lifecycle'

const DEFAULT_STORAGE_KEY = 'pipelined-feedback'
const DEFAULT_POSITION: WidgetPosition = 'bottom-right'

export class PipelinedWidget extends LitElement {
	static properties = {
		storageKey: { type: String, attribute: 'storage-key' },
		position: { type: String },
		sync: { attribute: false },
		user: { attribute: false },
		auth: { attribute: false },
		directory: { attribute: false },
		widgetState: { state: true },
		authSession: { state: true },
		repositionTick: { state: true },
	}

	declare storageKey: string
	declare position: string
	declare sync?: SyncPort | null
	declare user?: WidgetUser | null
	declare auth?: AuthPort | null
	declare directory?: DirectoryPort | null
	private declare widgetState?: WidgetState
	private declare authSession: AuthSession
	private declare repositionTick: number

	private anchors: AnchorPort = createXPathAnchorAdapter()
	private pages = createLocationPageAdapter()
	private fallbackAuth: AuthPort = createStubAuthAdapter()
	private stateManager: WidgetStateManager
	private lifecycle: ReturnType<typeof createComponentLifecycle>
	private renderer = createWidgetRenderer()
	private clickHandler?: ClickHandler
	private submitHandler?: SubmitHandler
	private formSubmitHandler?: FormSubmitHandler
	private threadListKeydownHandler?: ThreadListKeydownHandler
	private composerEnterHandler?: ComposerEnterHandler
	private menuKeydownHandler?: MenuKeydownHandler
	private pinDragHandler?: PinDragHandler
	private previousMenuOpen = false
	private previousMode?: WidgetState['mode']
	private previousActiveThreadId: string | null = null
	private previousActiveDocId: string | null = null

	constructor() {
		super()

		this.storageKey = DEFAULT_STORAGE_KEY
		this.position = DEFAULT_POSITION
		this.repositionTick = 0
		this.authSession = createInitialAuthSession()

		this.stateManager = createWidgetStateManager({
			storage: createLocalStorageAdapter(),
			anchors: this.anchors,
			ids: createCryptoIdAdapter(),
			clock: createSystemClockAdapter(),
			page: this.pages,
			// Resolved lazily: Lit assigns properties after construction, so the
			// sync port is not readable yet at this point.
			sync: () => this.sync ?? null,
		})

		this.lifecycle = createComponentLifecycle({
			stateManager: this.stateManager,
			host: this,
			onViewportChange: () => {
				this.repositionTick += 1
			},
		})
	}

	connectedCallback(): void {
		super.connectedCallback()

		const storageKey = this.getAttribute('storage-key') || this.storageKey || DEFAULT_STORAGE_KEY
		this.storageKey = storageKey

		const position = parsePosition(this.getAttribute('position') ?? this.position, DEFAULT_POSITION)

		this.lifecycle.initialize(
			storageKey,
			state => {
				this.widgetState = state
			},
			position,
		)

		void this.restoreSession()
	}

	private get authPort(): AuthPort {
		return this.auth ?? this.fallbackAuth
	}

	private async restoreSession(): Promise<void> {
		const restored = await this.authPort.restore()
		if (!restored) return

		this.authSession = authenticate(this.authSession, restored)
		await this.onAuthenticated()
	}

	/**
	 * Reads and realtime both need a token, and the first load runs during
	 * initialize() — before anyone has signed in. So refetch once the session
	 * exists, and only then start watching for other clients' changes.
	 */
	private async onAuthenticated(): Promise<void> {
		await this.stateManager.reload()

		// Names come from a team-scoped endpoint, so this needs the session too.
		await this.loadDirectory()

		await this.sync?.watch?.(this.pages.current())
	}

	/**
	 * Fills the author-id -> name map. Without it every author but the signed-in
	 * user renders "Unknown", since the backend hides other users' records.
	 */
	private async loadDirectory(): Promise<void> {
		if (!this.directory) return

		const entries = await this.directory.load(this.pages.current())
		this.stateManager.applyDirectory(entries)
	}

	private async stopWatching(): Promise<void> {
		await this.sync?.unwatch?.()
	}

	private async submitLogin(form: HTMLFormElement): Promise<void> {
		if (this.authSession.status === 'pending') return

		const data = new FormData(form)
		const credentials = {
			email: String(data.get('email') ?? ''),
			password: String(data.get('password') ?? ''),
		}

		const check = validateCredentials(credentials)
		if (!check.ok) {
			this.authSession = setAuthError(check.error)
			return
		}

		this.authSession = setAuthPending(this.authSession)

		const result = await this.authPort.signIn(credentials)
		this.authSession = result.ok ? authenticate(this.authSession, result.user) : setAuthError(result.error)

		if (result.ok) await this.onAuthenticated()
	}

	/**
	 * Who a new message is attributed to. An id rather than a name: the record
	 * stores a relation, and names are resolved for display from the directory.
	 */
	private currentAuthor(): AuthorId | null {
		return resolveAuthorId({ user: this.user, session: this.authSession.user })
	}

	/**
	 * Applies data pushed by a realtime backend. Transient UI state is left
	 * alone, so an update from another client cannot close an open panel.
	 */
	applySnapshot(snapshot: SyncSnapshot): void {
		this.stateManager.applySnapshot(snapshot)
	}

	/** Clears the session and drops back to the login view. */
	async signOut(): Promise<void> {
		// Stop listening first: the subscription is only authorized while the
		// session lasts, and the data behind it is no longer ours to show.
		await this.stopWatching()
		await this.authPort.signOut()
		this.authSession = signOut()
		this.stateManager.applySnapshot({ threads: [], docs: [] })
		// The directory holds other people's names; it is not ours to keep once
		// the session that authorized reading it is gone.
		this.stateManager.applyDirectory([])
	}

	disconnectedCallback(): void {
		super.disconnectedCallback()
		this.lifecycle.cleanup()
		this.threadListKeydownHandler?.detach()
		this.composerEnterHandler?.detach()
		this.menuKeydownHandler?.detach()
		this.pinDragHandler?.detach()
	}

	protected firstUpdated(): void {
		this.submitHandler = createSubmitHandler(this.stateManager, () => this.currentAuthor())
		this.clickHandler = createClickHandler({
			stateManager: this.stateManager,
			currentUser: () => this.authSession.user ?? this.user ?? null,
			onSignOut: () => void this.signOut(),
		})
		this.formSubmitHandler = createFormSubmitHandler({
			shadow: this.renderRoot as ShadowRoot,
			submitHandler: this.submitHandler,
		})
		this.threadListKeydownHandler = createThreadListKeydownHandler({
			host: this,
			shadow: this.renderRoot as ShadowRoot,
		})
		this.composerEnterHandler = createComposerEnterHandler({ host: this })
		this.menuKeydownHandler = createMenuKeydownHandler({
			stateManager: this.stateManager,
			target: window,
		})
		this.pinDragHandler = createPinDragHandler({
			stateManager: this.stateManager,
			host: this,
			shadow: this.renderRoot as ShadowRoot,
		})
		this.pinDragHandler.attach()
	}

	private handleClick = (event: Event) => {
		this.clickHandler?.(event, this.renderRoot as ShadowRoot)
	}

	private handleSubmit = (event: Event) => {
		const form = event.target
		if (form instanceof HTMLFormElement && form.id === LOGIN_FORM_ID) {
			event.preventDefault()
			void this.submitLogin(form)
			return
		}

		this.formSubmitHandler?.(event as SubmitEvent)
	}

	private handleInput = (event: Event) => {
		const target = event.target
		if (target instanceof HTMLInputElement && target.id === 'menu-search-input') {
			this.stateManager.setMenuQuery(target.value)
		}
	}

	private locate(threads: ReadonlyArray<Thread>): ReadonlyArray<LocatedThread> {
		return threads.map(thread => ({ thread, position: this.anchors.locate(thread.anchor) }))
	}

	private locateDocs(docs: ReadonlyArray<Doc>): ReadonlyArray<LocatedDoc> {
		return docs.map(doc => ({ doc, position: this.anchors.locate(doc.anchor) }))
	}

	protected updated(): void {
		const state = this.widgetState
		if (!state) return

		const shadow = this.renderRoot as ShadowRoot
		const justStartedComposingThread = state.mode === 'composing-thread' && this.previousMode !== 'composing-thread'
		const justStartedComposingDoc = state.mode === 'composing-doc' && this.previousMode !== 'composing-doc'
		const justOpenedThread = state.activeThreadId !== null && state.activeThreadId !== this.previousActiveThreadId
		const justOpenedDoc = state.activeDocId !== null && state.activeDocId !== this.previousActiveDocId

		const justOpenedMenu = state.menu.isOpen && !this.previousMenuOpen
		this.previousMenuOpen = state.menu.isOpen

		if (justOpenedMenu) {
			shadow.getElementById('menu-search-input')?.focus()
		} else if (justStartedComposingThread) {
			shadow.getElementById('comment-input')?.focus()
		} else if (justStartedComposingDoc) {
			shadow.getElementById('doc-input')?.focus()
		} else if (justOpenedThread) {
			shadow.getElementById('reply-input')?.focus()
		} else if (justOpenedDoc) {
			shadow.getElementById('correction-input')?.focus()
		}

		this.previousMode = state.mode
		this.previousActiveThreadId = state.activeThreadId
		this.previousActiveDocId = state.activeDocId
	}

	protected render() {
		if (!this.widgetState) return html``

		// The login view needs none of the anchor maths below.
		if (!isAuthenticated(this.authSession)) {
			return html`
				<div @click=${this.handleClick} @submit=${this.handleSubmit}>
					${this.renderer.render({
						state: this.widgetState,
						located: [],
						locatedDocs: [],
						draftPosition: null,
						activeThread: null,
						activePosition: null,
						activeDoc: null,
						activeDocPosition: null,
						orphaned: [],
						panelThreads: [],
						panelDocs: [],
						auth: this.authSession,
					})}
				</div>
			`
		}

		void this.repositionTick

		const located = this.locate(this.stateManager.getVisibleThreads())
		const orphaned = located.filter(entry => entry.position === null).map(entry => entry.thread)
		const locatedDocs = this.locateDocs(this.stateManager.getVisibleDocs())
		const pendingAnchor = this.widgetState.pendingAnchor
		const activeThread = this.stateManager.getActiveThread()
		const activePosition = activeThread ? this.anchors.locate(activeThread.anchor) : null
		const activeDoc = this.stateManager.getActiveDoc()
		const activeDocPosition = activeDoc ? this.anchors.locate(activeDoc.anchor) : null

		return html`
			<div @click=${this.handleClick} @submit=${this.handleSubmit} @input=${this.handleInput}>
				${this.renderer.render({
					state: this.widgetState,
					located,
					locatedDocs,
					draftPosition: pendingAnchor ? this.anchors.locate(pendingAnchor) : null,
					activeThread,
					activePosition,
					activeDoc,
					activeDocPosition,
					orphaned,
					panelThreads: this.stateManager.getThreadsForPage(),
					panelDocs: this.stateManager.getDocsForPage(),
					auth: this.authSession,
				})}
			</div>
		`
	}
}

if (!customElements.get('pipelined-widget')) {
	customElements.define('pipelined-widget', PipelinedWidget)
}
