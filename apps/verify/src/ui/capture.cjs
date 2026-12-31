const { createRequire } = require('node:module')
const path = require('node:path')

const [, , repo, url, screenshot, timeoutArg] = process.argv
const timeout = Number(timeoutArg)
const MAX_ERRORS = 100
const MAX_LENGTH = 2000
const print = value => process.stdout.write(JSON.stringify(value))

const playwright = () => {
	for (const base of [repo, __dirname]) {
		const load = createRequire(path.join(base, 'noop.js'))
		for (const name of ['playwright', 'playwright-core', '@playwright/test']) {
			try {
				return load(name)
			} catch {}
		}
	}
}

const main = async () => {
	const pw = playwright()
	if (!pw) return print({ missing: true })

	let browser
	let reason = ''
	for (const options of [{ channel: 'chrome' }, {}]) {
		try {
			browser = await pw.chromium.launch({ headless: true, ...options })
			break
		} catch (error) {
			reason = String(error.message).split('\n')[0]
		}
	}
	if (!browser) return print({ browser: reason })

	const page = await browser.newPage({ viewport: { width: 1280, height: 800 } })
	const result = { status: 0, title: '', errors: [], console: [], error: '', omitted: 0 }
	const keep = (list, text) => {
		if (list.length < MAX_ERRORS) list.push(text.slice(0, MAX_LENGTH))
		else result.omitted += 1
	}
	page.on('pageerror', error => keep(result.errors, String(error.message ?? error)))
	page.on('console', message => message.type() === 'error' && keep(result.console, message.text()))

	try {
		const response = await page.goto(url, { waitUntil: 'load', timeout })
		result.status = response ? response.status() : 0
		await page.waitForLoadState('networkidle', { timeout: 5000 }).catch(() => {})
		result.title = await page.title()
	} catch (error) {
		result.error = String(error.message).split('\n')[0]
	}
	await page.screenshot({ path: screenshot }).catch(() => {})
	await browser.close()
	print(result)
}

main().catch(error => {
	print({ fatal: String(error?.stack ?? error) })
})
