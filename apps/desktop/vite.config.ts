import solid from '@solidjs/vite-plugin'
import tailwindcss from '@tailwindcss/vite'
import { resolve } from 'node:path'
import { defineConfig } from 'vite'
import { intlayer } from 'vite-intlayer'

export default defineConfig({
	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
	},
	envPrefix: ['VITE_', 'TAURI_'],
	resolve: {
		alias: { _: resolve(import.meta.dirname, './src') },
	},
	plugins: [solid(), tailwindcss(), intlayer()],
})
