# Pipelined browser extension

Built with [WXT](https://wxt.dev/guide/installation), targeting Chrome Manifest V3.

From the repository root:

```sh
pnpm install
pnpm ext:dev
```

Development builds the widget dependency first, then starts WXT on port 5180
with browser startup and extension reloading. To load the extension manually,
enable Developer mode at `chrome://extensions` and load
`apps/pipelined-chrome-extension/.output/chrome-mv3-dev` as an unpacked extension.

```sh
pnpm ext:typecheck
pnpm ext:build
pnpm ext:zip
pnpm ext:test
```

Load `.output/chrome-mv3` for the production extension. ZIP archives are written
to `.output/`. The old CRXJS `dist/` directory is no longer used.

Copy `.env.example` to `.env` in this directory to configure
`VITE_POCKETBASE_URL` (default: `https://folio.journ.app`). Restart WXT after
changing it. The extension uses Folio’s feedback API and shared widget package.

Register the site’s hostname in a Folio project before saving feedback.
The signed-in user must have access to that project.
Signing in alone does not grant access to an unregistered site.

## Structure

- `wxt.config.ts`: manifest metadata, permissions, and build configuration.
- `src/entrypoints/popup/`: popup and per-origin widget toggle.
- `src/entrypoints/content.ts`: isolated-world extension storage bridge.
- `src/entrypoints/background.ts`: PocketBase network requests using extension
  host permissions, restricted to the configured backend and widget endpoints.
- `src/entrypoints/main-world.content.ts`: main-world Lit widget with PocketBase
  authentication, the Folio member directory, and Folio feedback sync.
- `src/shared/`: storage keys, enabled origins, and backend configuration.

Both content scripts run on HTTP and HTTPS pages. The isolated script signals
the main-world script through DOM attributes. The popup preserves the existing
`pipelined:enabled-origins` storage key and shows the widget by default unless
the current origin was disabled. Feedback keeps its existing per-origin key.

The main-world widget sends its PocketBase requests through the isolated script
to the background worker. This keeps login and data requests independent of the
host page's `connect-src` policy. Remote updates poll every five seconds while
signed in; disabling the widget or signing out stops polling.

Hash-router navigation (`#/...` and `#!/...`) uses a separate page identifier
for each screen. On route changes, the extension remounts the widget, clears
unfinished placement drafts, and stops the previous page's polling. Browser
back/forward and history API navigation also switch the active page.

Run the extension's transport and polling tests with
`pnpm --filter @thom/chrome-extension test:run` (Node 22.6+).

After rebuilding, check an HTTP/HTTPS page: the widget should mount, toggling
it in the popup should remove and restore it, and its PocketBase login and
sync should work. Reload the page after replacing the old extension build.
