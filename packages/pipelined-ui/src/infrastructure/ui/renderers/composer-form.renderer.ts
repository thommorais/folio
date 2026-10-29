import { html, nothing, type TemplateResult } from 'lit'
import { unsafeSVG } from 'lit/directives/unsafe-svg.js'
import { iconSend } from '../icons/widget.icons'

export type ComposerFormOptions = {
	readonly formClass: string
	readonly formId: string
	readonly textareaId: string
	readonly placeholder: string
	readonly submitLabel: string
	readonly threadId?: string
	readonly correctionDocId?: string
}

export const renderComposerForm = (options: ComposerFormOptions): TemplateResult => html`
	<form
		class="${options.formClass}"
		id="${options.formId}"
		data-reply-form="${options.threadId ?? nothing}"
		data-correction-form="${options.correctionDocId ?? nothing}"
	>
		<textarea
			class="composer-input"
			id="${options.textareaId}"
			rows="1"
			placeholder="${options.placeholder}"
			data-thread-id="${options.threadId ?? nothing}"
			data-doc-id="${options.correctionDocId ?? nothing}"
		></textarea>
		<div class="composer-footer">
			<button type="submit" class="btn-solid btn-dark composer-send">
				${unsafeSVG(iconSend)}<span>${options.submitLabel}</span>
			</button>
		</div>
	</form>
`
