import { browser } from 'wxt/browser'
import { isEnabled, setEnabled } from '../../shared/enabled-origins'

const originOf = (url: string | undefined) => {
	if (!url) return null
	try {
		const { origin, protocol } = new URL(url)
		return protocol === 'http:' || protocol === 'https:' ? origin : null
	} catch {
		return null
	}
}

const init = async () => {
	const originLabel = document.getElementById('origin') as HTMLParagraphElement
	const description = document.getElementById('description') as HTMLParagraphElement
	const toggle = document.getElementById('toggle') as HTMLInputElement

	const [tab] = await browser.tabs.query({ active: true, currentWindow: true })
	const origin = originOf(tab?.url)

	if (!origin) {
		originLabel.textContent = 'No site'
		description.textContent = 'Pipelined only runs on http and https pages.'
		toggle.disabled = true
		return
	}

	originLabel.textContent = origin
	toggle.checked = await isEnabled(origin)
	toggle.disabled = false

	toggle.addEventListener('change', () => {
		void setEnabled(origin, toggle.checked)
	})
}

void init()
