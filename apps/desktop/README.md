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
  `packages/desktop-adapter-fixtures`. The account exists only in the fixtures.
- `src-tauri/src/lib.rs` contains thin command handlers.
- `packages/folio-search` is the in-process search index behind the palette,
  shared with the CLI's `folio search`; `src-tauri/src/state.rs` is the
  composition root. It wires the Markdown
  adapter into the application ports and holds the open workspace.
- `src-tauri/src/feed.rs` listens on the `verify-events` socket, holds the live
  runs and waiting reviews, and emits `checks-changed` to the UI.
- `src-tauri/src/dto.rs` maps domain records to UI responses.
- The domain and application crates are unchanged by the desktop app.

## Run

```
pnpm install
pnpm --filter @thom/desktop tauri:dev
```

Open a folder containing `folio.toml`. The app remembers the last folder.

Screens: Home, Inbox (derived from handoffs and open feedback), My work, Recent,
Knowledge, Checks, the project Overview, Tickets (tree, board and map, detail,
activity), Plans, Docs, Activity, Log permalink, Journal, Decisions, Interviews,
Settings, Search, the command palette (`cmd+k`) and the shortcut sheet (`?`).
Ticket create/edit (including parent, tags, note and a decision answer), project
create/rename/describe/archive, plan and knowledge create/edit, plan steps,
decision revisions and status changes, feedback create-ticket/resolve/dismiss/reopen,
interview answers, doc and journal entries, and Git sync write in place.
Checks shows live runs and waiting reviews from the socket. "Run checks" starts
`folio-verify` when it is on PATH. Every other surface reads the Markdown files.

The app runs as a single instance and focuses its window when launched again.
It restores the last window size, position and full-screen state.
The native menu covers the app, edit and window actions. Dock badges and release
signing are not implemented.

## Build

```
pnpm --filter @thom/desktop build
pnpm --filter @thom/desktop tauri:build
```

## Current commands

| Command | Purpose |
| --- | --- |
| `open_workspace` | Validate a workspace and build the application facade |
| `create_workspace` | Write `folio.toml` and the workspace folders |
| `workspace_status` | Workspace name, root, project and ticket counts |
| `list_projects` / `create_project` | Project list and create |
| `list_tickets` / `show_ticket` | Tickets of a project, and one ticket |
| `create_ticket` / `edit_ticket` / `set_ticket_status` / `resolve_ticket` | Ticket writes, note edits and answers |
| `list_entries` / `show_entry` / `create_entry` / `save_entry` | Entries filtered by ticket, plan or kind, and their writes |
| `list_plans` / `show_plan` / `create_plan` / `update_plan` | Plans of a project and their writes |
| `list_ticket_events` | The append-only history of one ticket |
| `list_decisions` / `show_decision` / `decision_versions` / `set_decision_status` / `revise_decision` | ADRs, their archived versions, status and revisions |
| `list_interviews` / `show_interview` / `answer_interview_question` / `skip_interview_question` / `complete_interview` / `finish_interview` | Interview rooms and answers |
| `list_knowledge` / `show_knowledge` / `create_knowledge` / `update_knowledge` | Workspace knowledge notes |
| `search` | Indexed hits across tickets, entries, plans, decisions, interviews, feedback and knowledge |
| `list_feedback` / `show_feedback` / `resolve_feedback` / `dismiss_feedback` / `reopen_feedback` / `link_feedback` | Captured feedback items and their writes |
| `rename_project` / `describe_project` / `archive_project` | Project writes |
| `sync_status` / `sync_init` / `sync_pull` / `sync_commit` / `sync_push` | Git status and operations |
| `verify_available` / `run_verify` | Find and run folio-verify |
| `list_runs` / `waiting_reviews` | Check runs and the reviews that wait for the human |

Still not exposed: claims.

Out of scope: authentication, members and share links. This is a local
Git-backed workspace with no web client.
