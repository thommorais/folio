import { defineConfig } from 'wxt'

export default defineConfig({
	srcDir: 'src',
	imports: false,
	manifestVersion: 3,
	manifest: {
		name: 'Pipelined',
		description: 'Leave pinned feedback on any page.',
		action: { default_title: 'Pipelined' },
		permissions: ['storage', 'activeTab'],
		host_permissions: ['http://*/*', 'https://*/*'],
	},
	dev: {
		server: { port: 5180, strictPort: true },
	},
	vite: () => ({
		build: { target: 'es2022' },
	}),
})
