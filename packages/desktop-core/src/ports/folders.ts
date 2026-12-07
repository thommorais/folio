type FolderPickerPort = {
	readonly pick: () => Promise<string | undefined>
}

export type { FolderPickerPort }
