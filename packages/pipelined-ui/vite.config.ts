import { resolve } from 'node:path'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'
import dts from 'vite-plugin-dts'
import { shadowDomProperties } from './vite-plugins/shadow-dom-properties.ts'

// https://vite.dev/config/
export default defineConfig({
	plugins: [
		tailwindcss(),
		shadowDomProperties(),
		dts({
			// The root tsconfig is a solution file with no `files`, so the plugin
			// must be pointed at the one that actually includes src.
			tsconfigPath: 'tsconfig.app.json',
			compilerOptions: { noEmit: false, declaration: true, emitDeclarationOnly: true },
			include: ['src/**/*.ts'],
			exclude: ['src/**/*.test.ts', 'node_modules'],
		}),
	],
	build: {
		target: 'es2022',
		lib: {
			entry: resolve(import.meta.dirname, 'src/index.ts'),
			formats: ['es'],
			fileName: 'index',
		},
	},
})
