export const ENABLED_STORAGE_KEY = 'pipelined:enabled-origins'

export const storageKeyForOrigin = (origin: string) => `pipelined-feedback:${origin}`
