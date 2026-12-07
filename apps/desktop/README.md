# folio desktop

Tauri 2 desktop shell for the local Rust backend.

## Architecture

```
Solid UI  ──invoke──►  Tauri commands  ──►  folio-application
                                              │
                                              ▼
                                      folio-adapter-markdown
```

- The UI is Solid 2 with `@journ/bloom-solid`, in the layout of courtex
  `apps/staff`: `app/container.tsx` is the only place that imports adapters,
  `features/*` hold pages and their xstate machines, `components/ui` wraps
  bloom.
- Domain types and ports live in `packages/desktop-core`. Inside Tauri the
  container uses `packages/desktop-adapter-tauri`. In a plain browser
  (`pnpm --filter @thom/desktop dev`) it uses
  `packages/desktop-adapter-fixtures`. Inbox, checks and the account always
  come from fixtures until the backend serves them.
- `src-tauri/src/lib.rs` contains thin command handlers.
- `src-tauri/src/state.rs` is the composition root. It wires the Markdown
  adapter into the application ports and holds the open workspace.
- `src-tauri/src/dto.rs` maps domain records to UI responses.
- The domain and application crates are unchanged by the desktop app.

## Run

```
pnpm install
pnpm --filter @thom/desktop tauri:dev
```

Open a folder containing `folio.toml`. The app remembers the last folder.
The UI is read-only: Home, the ticket tree, ticket detail and activity.
Other screens are placeholders.

## Build

```
pnpm --filter @thom/desktop build
pnpm --filter @thom/desktop tauri:build
```

## Current commands

| Command | Purpose |
| --- | --- |
| `open_workspace` | Validate a workspace and build the application facade |
| `workspace_status` | Workspace name, root, project and ticket counts |
| `list_projects` | Project list |
| `list_tickets` | Tickets for one project |
| `show_ticket` | One ticket with body, note and resolution |
| `list_entries` | Entries of a project, or of one ticket |

Editing, capture, sync and navigation are not wired into this scaffold yet.
