import type { Plugin } from 'vite'

const PROPERTY_RULE = /@property\s+(--[\w-]+)\s*\{([^}]*)\}/g
const INITIAL_VALUE = /initial-value:\s*([^;]+)/
const SELECTOR = ':host,*,::before,::after,::backdrop'

/**
 * `@property` only registers at the document level: the spec has the browser
 * ignore the at-rule inside a shadow root, so every `--tw-*` custom property
 * Tailwind v4 relies on resolves to the guaranteed-invalid value there and any
 * declaration referencing one is dropped, silently removing borders and shadows.
 *
 * Tailwind ships a fallback assigning the same defaults, but hides it behind an
 * `@supports` query aimed at Safari and Firefox, so Chrome never applies it.
 * This mirrors each registration's `initial-value` into a plain rule instead,
 * which keeps the defaults in step with whatever Tailwind version is installed.
 *
 * The properties are registered `inherits: false`, so `:host` alone would not
 * reach any children and the rule has to match every element.
 *
 * The minifier shortens `::before`/`::after` to their single-colon form, so the
 * built rule reads `:host,*,:before,:after`. Do not confuse it with Tailwind's
 * own `@supports` fallback, which emits a similar `*,:before,:after` rule that
 * Chrome skips -- when checking the output, strip `@supports` blocks first.
 *
 * Removing this plugin makes every translate utility silently stop working
 * inside the shadow root: `.dock-center-left` computes `translate: none`
 * instead of `0px -50%`. `translate-vars.test.ts` guards that.
 */
export const shadowDomProperties = (): Plugin => ({
	name: 'pipelined:shadow-dom-properties',

	/**
	 * Left at the default stage on purpose: Tailwind has compiled the sheet by
	 * now, but Vite has not yet wrapped it in a JS module for `?inline`, so the
	 * code here is still CSS.
	 */
	transform(code, id) {
		if (!id.includes('.css')) return null
		if (!code.includes('@property')) return null

		const defaults: string[] = []
		for (const [, name, body] of code.matchAll(PROPERTY_RULE)) {
			// A registration with no initial-value starts out guaranteed-invalid,
			// which is what `initial` reproduces.
			const initial = body.match(INITIAL_VALUE)?.[1]?.trim() ?? 'initial'
			defaults.push(`${name}:${initial}`)
		}

		if (defaults.length === 0) return null

		return { code: `${code}\n${SELECTOR}{${defaults.join(';')}}\n`, map: null }
	},
})
