import type { FolderPickerPort } from '@thom/desktop-core/ports/folders'

type OpenDialog = (options: { readonly directory: true; readonly multiple: false }) => Promise<string | null>

const createTauriFolderPicker = (open: OpenDialog): FolderPickerPort => ({
	pick: async () => {
		try {
			return (await open({ directory: true, multiple: false })) ?? undefined
		} catch {
			return undefined
		}
	},
})

export { createTauriFolderPicker }
export type { OpenDialog }
