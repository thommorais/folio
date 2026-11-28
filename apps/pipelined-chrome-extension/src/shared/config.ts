/**
 * Where the widget authenticates. Vite inlines this at build time, so a
 * different backend is a rebuild rather than a code change.
 */
export const POCKETBASE_URL = import.meta.env.VITE_POCKETBASE_URL ?? 'https://folio.journ.app'
