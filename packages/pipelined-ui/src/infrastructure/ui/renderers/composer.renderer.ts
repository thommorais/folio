import { html, type TemplateResult } from 'lit'
import { tv } from 'tailwind-variants'
import type { ResolvedPin } from '../../../application/ports/anchor.port'
import type { PinKind } from '../../../domain/value-objects/widget-state.vo'
import { FLOATING_PANEL_COMPOUND_VARIANTS, placeAroundPoint } from '../../utils/viewport-placement.utils'
import { renderComposerForm } from './composer-form.renderer'

export type ComposerRenderer = {
	renderComposer: (position: ResolvedPin, kind: PinKind) => TemplateResult
}

const ESTIMATED_SIZE = { width: 336, height: 160 }

const composer = tv({
	base: 'composer',
	variants: {
		horizontal: {
			left: 'composer-left',
			right: '',
		},
		vertical: {
			above: 'composer-above',
			below: 'composer-below',
		},
	},
	compoundVariants: FLOATING_PANEL_COMPOUND_VARIANTS,
})

const FORM_BY_KIND: Record<PinKind, { formId: string; textareaId: string; placeholder: string; submitLabel: string }> =
	{
		thread: {
			formId: 'new-thread-form',
			textareaId: 'comment-input',
			placeholder: 'Start a new thread...',
			submitLabel: 'Post comment',
		},
		doc: {
			formId: 'new-doc-form',
			textareaId: 'doc-input',
			placeholder: 'Write documentation...',
			submitLabel: 'Post documentation',
		},
	}

export const createComposerRenderer = (): ComposerRenderer => ({
	renderComposer: (position: ResolvedPin, kind: PinKind): TemplateResult => {
		const placement = placeAroundPoint(position.x, position.y, ESTIMATED_SIZE)
		const form = FORM_BY_KIND[kind]

		return html`
			<div
				class="${composer({ horizontal: placement.horizontal, vertical: placement.vertical })}"
				style="left: ${position.x}px; top: ${position.y}px;"
			>
				${renderComposerForm({
					formClass: '',
					formId: form.formId,
					textareaId: form.textareaId,
					placeholder: form.placeholder,
					submitLabel: form.submitLabel,
				})}
			</div>
		`
	},
})
