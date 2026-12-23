import solid from '@solidjs/vite-plugin'
import { resolve } from 'node:path'
import { intlayer } from 'vite-intlayer'
import { defineConfig } from 'vitest/config'

export default defineConfig({
	plugins: [solid(), intlayer()],
	resolve: {
		alias: { _: resolve(import.meta.dirname, './src') },
		conditions: ['solid', 'browser'],
		dedupe: ['solid-js', '@solidjs/web'],
	},
	test: {
		include: ['src/**/*.test.{ts,tsx}'],
		environment: 'happy-dom',
		restoreMocks: true,
		css: { include: [/src\/styles\.css/] },
	},
})
