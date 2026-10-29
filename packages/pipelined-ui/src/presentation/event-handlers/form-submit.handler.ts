import type { SubmitHandler } from './submit.handler'

export type FormSubmitHandler = (event: SubmitEvent) => void

type FormSubmitHandlerConfig = {
	shadow: ShadowRoot
	submitHandler: SubmitHandler
}

export const createFormSubmitHandler =
	({ shadow, submitHandler }: FormSubmitHandlerConfig): FormSubmitHandler =>
	(event: SubmitEvent): void => {
		const form = event.target
		if (!(form instanceof HTMLFormElement)) return

		event.preventDefault()

		if (form.id === 'new-thread-form') {
			submitHandler.submitNewThread(shadow)
			return
		}

		if (form.id === 'new-doc-form') {
			submitHandler.submitNewDoc(shadow)
			return
		}

		const replyThreadId = form.getAttribute('data-reply-form')
		if (replyThreadId) {
			submitHandler.submitReply(shadow, replyThreadId)
			return
		}

		const correctionDocId = form.getAttribute('data-correction-form')
		if (correctionDocId) submitHandler.submitCorrection(shadow, correctionDocId)
	}
