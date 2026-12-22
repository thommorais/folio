import { createEffect, createMemo, createSignal } from 'solid-js'

const HIGHLIGHT_MS = 600

type Marked = {
	readonly subject: string | undefined
	readonly keys: ReadonlySet<string>
	readonly since: ReadonlyMap<string, number>
}

const createHighlight = (keys: () => readonly string[] | undefined, scope?: () => string) => {
	const [expired, setExpired] = createSignal(0)
	const marked = createMemo<Marked | undefined>(previous => {
		const current = keys()
		const subject = scope?.()
		if (current === undefined) return undefined
		const now = Date.now()
		const since = new Map<string, number>()
		if (previous !== undefined && previous.subject === subject) {
			for (const key of current) {
				const started = previous.keys.has(key) ? previous.since.get(key) : now
				if (started !== undefined && now - started < HIGHLIGHT_MS) since.set(key, started)
			}
		}
		return { subject, keys: new Set(current), since }
	})

	createEffect(
		() => marked()?.since,
		since => {
			if (since === undefined || since.size === 0) return
			const end = Math.max(...since.values()) + HIGHLIGHT_MS
			const timer = setTimeout(() => setExpired(count => count + 1), end - Date.now())
			return () => clearTimeout(timer)
		},
	)

	return (key: string): boolean => {
		expired()
		const started = marked()?.since.get(key)
		return started !== undefined && Date.now() - started < HIGHLIGHT_MS
	}
}

export { createHighlight, HIGHLIGHT_MS }
