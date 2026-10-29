import { html, nothing, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { tv } from 'tailwind-variants'
import type { ResolvedPin } from '../../../application/ports/anchor.port'
import type { Doc } from '../../../domain/entities/doc.entity'
import type { Thread } from '../../../domain/entities/thread.entity'
import { WIDGET_COMMANDS } from '../../../domain/services/menu.service'
import type { AuthSession } from '../../../domain/value-objects/auth-session.vo'
import { isAuthenticated } from '../../../domain/value-objects/auth-session.vo'
import { createAuthorNamer } from '../../../domain/value-objects/author.vo'
import { visibleCommands } from '../../../domain/value-objects/menu-state.vo'
import { positionClass } from '../../../domain/value-objects/preferences.vo'
import { isPlacing, placingKind, type WidgetState } from '../../../domain/value-objects/widget-state.vo'
import { iconChat } from '../icons/widget.icons'
import tailwindStyles from '../styles/tailwind.css?inline'
import { createButtonRenderer } from './button.renderer'
import { createComposerRenderer } from './composer.renderer'
import { createDocRenderer } from './doc.renderer'
import { createLoginRenderer, LOGIN_TOGGLE_ID } from './login.renderer'
import { createMenuRenderer } from './menu.renderer'
import { createPanelRenderer } from './panel.renderer'
import type { LocatedDoc, LocatedThread } from './pin.renderer'
import { createPinRenderer } from './pin.renderer'
import { createThreadRenderer } from './thread.renderer'

const overlay = tv({
	base: 'overlay',
	variants: {
		arming: {
			true: 'overlay-arming',
		},
	},
})

export type WidgetViewModel = {
	readonly state: WidgetState
	readonly located: ReadonlyArray<LocatedThread>
	readonly locatedDocs: ReadonlyArray<LocatedDoc>
	readonly draftPosition: ResolvedPin | null
	readonly activeThread: Thread | null
	readonly activePosition: ResolvedPin | null
	readonly activeDoc: Doc | null
	readonly activeDocPosition: ResolvedPin | null
	readonly orphaned: ReadonlyArray<Thread>
	readonly panelThreads: ReadonlyArray<Thread>
	readonly panelDocs: ReadonlyArray<Doc>
	readonly auth: AuthSession
}

export type WidgetRenderer = {
	render: (view: WidgetViewModel) => TemplateResult
}

export const createWidgetRenderer = (): WidgetRenderer => {
	const buttonRenderer = createButtonRenderer()
	const composerRenderer = createComposerRenderer()
	const loginRenderer = createLoginRenderer()

	return {
		render: ({
			state,
			located,
			locatedDocs,
			draftPosition,
			activeThread,
			activePosition,
			activeDoc,
			activeDocPosition,
			orphaned,
			panelThreads,
			panelDocs,
			auth,
		}: WidgetViewModel): TemplateResult => {
			const kind = placingKind(state)

			// Rebuilt per render because the directory and session both change; the
			// renderers below must never see a raw author id.
			const authorNameOf = createAuthorNamer(state.directory, auth.user)
			const panelRenderer = createPanelRenderer(authorNameOf, auth.user ?? null)
			const menuRenderer = createMenuRenderer()
			const pinRenderer = createPinRenderer(authorNameOf)
			const threadRenderer = createThreadRenderer(authorNameOf, auth.user ?? null)
			const docRenderer = createDocRenderer(authorNameOf, auth.user ?? null)

			// Signed out: no pins and no panel, just a dock button that reveals the
			// login form. The regular dock is withheld because every command behind
			// it needs a signed-in user.
			if (!isAuthenticated(auth)) {
				return html`
					<style>
						${tailwindStyles}
					</style>
					<div class="dock ${positionClass(state.preferences.position)}">
						${state.isOpen ? loginRenderer.renderLogin(auth) : nothing}
						<div class="dock-pill">
							<button
								id="${LOGIN_TOGGLE_ID}"
								class="dock-btn"
								aria-expanded="${state.isOpen}"
								aria-label="${state.isOpen ? 'Hide sign in' : 'Sign in to Pipelined'}"
							>
								${unsafeSVG(iconChat)}
							</button>
						</div>
					</div>
				`
			}

			return html`
				<style>
					${tailwindStyles}
				</style>
				<div class="${overlay({ arming: isPlacing(state) })}">
					${pinRenderer.renderPins(
						located,
						locatedDocs,
						state.activeThreadId,
						state.activeDocId,
						state.drag?.moved ? state.drag : null,
					)}
					${
						kind && (state.mode === 'composing-thread' || state.mode === 'composing-doc')
							? pinRenderer.renderDraftPin(draftPosition, kind, state.drag)
							: nothing
					}
					${
						kind && (state.mode === 'composing-thread' || state.mode === 'composing-doc') && draftPosition
							? composerRenderer.renderComposer(draftPosition, kind)
							: nothing
					}
					${activeThread && activePosition ? threadRenderer.renderThread(activeThread, activePosition) : nothing}
					${activeDoc && activeDocPosition ? docRenderer.renderDoc(activeDoc, activeDocPosition) : nothing}
				</div>
				<div class="dock ${positionClass(state.preferences.position)}">
					${
						state.isOpen
							? panelRenderer.renderPanel(
									state.activePanelTab,
									panelThreads,
									orphaned,
									state.showResolved,
									panelDocs,
									state.preferences,
								)
							: nothing
					}
					${state.menu.isOpen ? menuRenderer.renderMenu(state, visibleCommands(WIDGET_COMMANDS, state)) : nothing}
					${buttonRenderer.renderDock(state)}
				</div>
			`
		},
	}
}
