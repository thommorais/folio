import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'

const config = defineConfig({
	test: {
		environment: 'happy-dom',
		setupFiles: ['./src/test/setup-env.ts'],
	},
	resolve: {
		alias: {
			'@thom/folio-domain': resolve(import.meta.dirname, '../folio-domain/src'),
			'@thom/folio-ui': resolve(import.meta.dirname, './src'),
		},
	},
})

// oxlint-disable-next-line import/no-default-export -- config
export default config
