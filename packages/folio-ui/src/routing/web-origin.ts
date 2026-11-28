import { ENVS } from '@thom/folio-ui/envs'

// The desktop webview's own origin is not a web address anyone can open, so
// links meant to leave the app use the configured web app instead.
const webOrigin = (): string => ENVS.PUBLIC_WEB_URL.replace(/\/$/, '') || window.location.origin

export { webOrigin }
