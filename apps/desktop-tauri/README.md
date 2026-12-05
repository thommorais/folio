# folio desktop

Tauri 2 desktop shell for the local Rust backend.

## Architecture

```
React UI  ──invoke──►  Tauri commands  ──►  folio-application
                                              │
                                              ▼
                                      folio-adapter-markdown
```

- The React app has no business logic. `src/api.ts` is the Tauri adapter.
- `src-tauri/src/lib.rs` contains thin command handlers.
- `src-tauri/src/state.rs` is the composition root. It wires the Markdown
  adapter into the application ports and holds the open workspace.
- `src-tauri/src/dto.rs` maps domain records to UI responses.
- The domain and application crates are unchanged by the desktop app.

## Run

```
pnpm install
pnpm --filter @thom/desktop-tauri tauri:dev
```

Open a folder containing `folio.toml`. The scaffold is read-only: projects,
tickets and ticket detail.

## Build

```
pnpm --filter @thom/desktop-tauri build
pnpm --filter @thom/desktop-tauri tauri:build
```

## Current commands

| Command | Purpose |
| --- | --- |
| `open_workspace` | Validate a workspace and build the application facade |
| `workspace_status` | Workspace name, root, project and ticket counts |
| `list_projects` | Project list |
| `list_tickets` | Tickets for one project |
| `show_ticket` | One ticket with body, note and resolution |

Editing, capture, sync and navigation are not wired into this scaffold yet.
