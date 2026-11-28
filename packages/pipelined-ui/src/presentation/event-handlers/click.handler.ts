import type { WidgetStateManager } from '../../application/use-cases/widget-state.manager'
import { isSelf } from '../../domain/value-objects/author.vo'
import { isWidgetPosition } from '../../domain/value-objects/preferences.vo'
import type { WidgetUser } from '../../domain/value-objects/user.vo'
import { LOGIN_TOGGLE_ID } from '../../infrastructure/ui/renderers/login.renderer'
import { SIGN_OUT_ID } from '../../infrastructure/ui/renderers/panel.renderer'

type ClickHandler = (event: Event, shadow: ShadowRoot) => void

type ClickHandlerConfig = {
	stateManager: WidgetStateManager
	/**
	 * A getter, not a value: the session changes while this handler lives, and
	 * the owner checks below must see the user who is signed in *now*.
	 */
	currentUser: () => WidgetUser | null
	/** Clears the session; the component owns the async work. */
	onSignOut: () => void
}

const attributeOf = (target: Element, selector: string, attribute: string): string | null =>
	target.closest(selector)?.getAttribute(attribute) ?? null

const createClickHandler =
	({ stateManager, currentUser, onSignOut }: ClickHandlerConfig): ClickHandler =>
	(event: Event): void => {
		const target = event.target
		if (!(target instanceof Element)) return

		if (target.closest(`#${LOGIN_TOGGLE_ID}`)) {
			stateManager.toggleOpen()
			return
		}

		if (target.closest('#dock-tool-btn')) {
			const { mode, lastTool } = stateManager.getState()
			if (mode === 'idle') stateManager.armPlacement(lastTool)
			else stateManager.cancelPlacement()
			return
		}

		if (target.closest('#dock-menu-btn')) {
			stateManager.toggleMenu()
			return
		}

		const commandId = attributeOf(target, '[data-command]', 'data-command')
		if (commandId) {
			stateManager.runCommand(commandId)
			return
		}

		if (target.closest('#panel-close-btn')) {
			stateManager.toggleOpen()
			return
		}

		if (target.closest('#show-resolved-btn')) {
			stateManager.toggleShowResolved()
			return
		}

		const panelTab = attributeOf(target, '[data-panel-tab]', 'data-panel-tab')
		if (panelTab === 'thread' || panelTab === 'doc' || panelTab === 'preferences') {
			stateManager.setPanelTab(panelTab)
			return
		}

		if (target.closest(`#${SIGN_OUT_ID}`)) {
			onSignOut()
			return
		}

		const position = attributeOf(target, '[data-position]', 'data-position')
		if (isWidgetPosition(position)) {
			stateManager.setPosition(position)
			return
		}

		const resolveId = attributeOf(target, '[data-resolve-thread]', 'data-resolve-thread')
		if (resolveId) {
			stateManager.toggleResolved(resolveId)
			return
		}

		const removeMessageId = attributeOf(target, '[data-remove-message]', 'data-remove-message')
		if (removeMessageId) {
			const threadId = attributeOf(target, '[data-remove-message]', 'data-thread-id')
			// A message is deleted only by its own author. The button is hidden for
			// everyone else, but hiding is not a check: the event can be forged.
			const message = stateManager
				.getVisibleThreads()
				.find(thread => thread.id === threadId)
				?.messages.find(candidate => candidate.id === removeMessageId)

			if (threadId && message && isSelf(message.author, currentUser())) {
				stateManager.deleteMessage(threadId, removeMessageId)
			}
			return
		}

		if (target.closest('[data-close-thread]')) {
			stateManager.openThread(null)
			return
		}

		const openId = attributeOf(target, '[data-open-thread]', 'data-open-thread')
		if (openId) {
			stateManager.openThread(openId)
			return
		}

		const pinId = attributeOf(target, '[data-pin-id]', 'data-pin-id')
		if (pinId) {
			const { activeThreadId } = stateManager.getState()
			stateManager.openThread(activeThreadId === pinId ? null : pinId)
			return
		}

		if (target.closest('[data-close-doc]')) {
			stateManager.openDoc(null)
			return
		}

		const openDocId = attributeOf(target, '[data-open-doc]', 'data-open-doc')
		if (openDocId) {
			stateManager.openDoc(openDocId)
			return
		}

		const docPinId = attributeOf(target, '[data-doc-pin-id]', 'data-doc-pin-id')
		if (docPinId) {
			const { activeDocId } = stateManager.getState()
			stateManager.openDoc(activeDocId === docPinId ? null : docPinId)
			return
		}

		const deleteDocId = attributeOf(target, '[data-delete-doc]', 'data-delete-doc')
		if (deleteDocId) {
			const doc = stateManager.getVisibleDocs().find(candidate => candidate.id === deleteDocId)
			if (doc && isSelf(doc.author, currentUser())) stateManager.deleteDoc(deleteDocId)
			return
		}

		const acceptCorrectionId = attributeOf(target, '[data-accept-correction]', 'data-accept-correction')
		if (acceptCorrectionId) {
			const docId = attributeOf(target, '[data-accept-correction]', 'data-doc-id')
			const doc = docId ? stateManager.getVisibleDocs().find(candidate => candidate.id === docId) : undefined
			// The doc's author adjudicates corrections on their own doc.
			if (docId && doc && isSelf(doc.author, currentUser())) {
				stateManager.acceptCorrection(docId, acceptCorrectionId)
			}
			return
		}

		const dismissCorrectionId = attributeOf(target, '[data-dismiss-correction]', 'data-dismiss-correction')
		if (dismissCorrectionId) {
			const docId = attributeOf(target, '[data-dismiss-correction]', 'data-doc-id')
			const doc = docId ? stateManager.getVisibleDocs().find(candidate => candidate.id === docId) : undefined
			if (docId && doc && isSelf(doc.author, currentUser())) {
				stateManager.dismissCorrection(docId, dismissCorrectionId)
			}
			return
		}

		const deleteCorrectionId = attributeOf(target, '[data-delete-correction]', 'data-delete-correction')
		if (deleteCorrectionId) {
			const docId = attributeOf(target, '[data-delete-correction]', 'data-doc-id')
			const doc = docId ? stateManager.getVisibleDocs().find(candidate => candidate.id === docId) : undefined
			const correction = doc?.corrections.find(candidate => candidate.id === deleteCorrectionId)
			// A correction is deleted by whoever wrote it, not by the doc's author.
			if (docId && correction && isSelf(correction.author, currentUser())) {
				stateManager.deleteCorrection(docId, deleteCorrectionId)
			}
		}
	}

export { createClickHandler }
export type { ClickHandler }
