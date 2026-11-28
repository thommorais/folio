import babel from '@rolldown/plugin-babel'
import tailwindcss from '@tailwindcss/vite'
import tanstackRouter from '@tanstack/router-plugin/vite'
import react, { reactCompilerPreset } from '@vitejs/plugin-react'
import wails from '@wailsio/runtime/plugins/vite'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'

// oxlint-disable-next-line import/no-default-export
export default defineConfig({
	root: 'frontend',
	server: {
		host: '127.0.0.1',
		port: Number(process.env.WAILS_VITE_PORT) || 9245,
		strictPort: true,
	},
	build: {
		outDir: 'dist',
		emptyOutDir: true,
		rolldownOptions: {
			output: {
				codeSplitting: {
					groups: [
						{
							name: 'react-vendor',
							test: /[\\/]node_modules[\\/](react|react-dom|scheduler|@tanstack[\\/]react-router)[\\/]/,
						},
					],
				},
			},
		},
	},
	plugins: [
		tanstackRouter({
			routesDirectory: resolve(import.meta.dirname, '../../packages/folio-ui/src/routes'),
			generatedRouteTree: resolve(import.meta.dirname, '../../packages/folio-ui/src/routeTree.gen.ts'),
			autoCodeSplitting: true,
			target: 'react',
		}),
		react(),
		babel({ presets: [reactCompilerPreset()] }),
		tailwindcss(),
		wails(resolve(import.meta.dirname, 'frontend/bindings')),
	],
	test: {
		root: '.',
		environment: 'node',
		include: ['frontend/src/**/*.test.ts'],
	},
	resolve: {
		alias: {
			'@thom/folio-domain': resolve(import.meta.dirname, '../../packages/folio-domain/src'),
			'@thom/folio-ui': resolve(import.meta.dirname, '../../packages/folio-ui/src'),
		},
	},
})
