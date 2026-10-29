import { tinykeys } from 'tinykeys'

export type ComposerEnterHandler = {
	detach: () => void
}

type ComposerEnterHandlerConfig = {
	host: HTMLElement
}

export const createComposerEnterHandler = ({ host }: ComposerEnterHandlerConfig): ComposerEnterHandler => {
	const unsubscribe = tinykeys(
		host,
		{
			Enter: event => {
				const target = event.composedPath()[0]
				if (!(target instanceof HTMLTextAreaElement) || !target.classList.contains('composer-input')) return

				event.preventDefault()
				target.form?.requestSubmit()
			},
		},
		{ ignore: () => false },
	)

	return {
		detach: unsubscribe,
	}
}
