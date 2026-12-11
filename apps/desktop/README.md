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
- `packages/folio-search` is the in-process search index behind the palette,
  shared with the CLI's `folio search`; `src-tauri/src/state.rs` is the
  composition root. It wires the Markdown
  adapter into the application ports and holds the open workspace.
- `src-tauri/src/dto.rs` maps domain records to UI responses.
- The domain and application crates are unchanged by the desktop app.

## Run

```
pnpm install
pnpm --filter @thom/desktop tauri:dev
```

Open a folder containing `folio.toml`. The app remembers the last folder.

Screens: Home, Inbox (derived from handoffs and open feedback), My work,
Knowledge, Checks, the project Overview, Tickets (tree, board and map, detail, activity),
Home, Inbox, My work, Recent, Knowledge, Checks, Plans, Docs, Activity, Log
permalink, Journal, Decisions, Interviews, Settings, Search, the command palette
(`cmd+k`) and the shortcut sheet (`?`).
Ticket create/edit (including parent, tags, note and a decision answer), project
create/rename/describe/archive, plan and knowledge create/edit, plan steps,
decision revisions and status changes, feedback create-ticket/resolve/dismiss,
interview answers, doc and journal entries, and Git sync write in place.
Checks shell out to `folio-verify` when it is on PATH. Every other surface reads
the Markdown files.

The app runs as a single instance and focuses its window when launched again.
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
| `list_interviews` / `show_interview` / `answer_interview_question` / `skip_interview_question` / `complete_interview` | Interview rooms and answers |
| `list_knowledge` / `show_knowledge` / `create_knowledge` / `update_knowledge` | Workspace knowledge notes |
| `search` | Indexed hits across tickets, entries, plans, decisions, interviews, feedback and knowledge |
| `list_feedback` / `show_feedback` / `resolve_feedback` / `dismiss_feedback` / `link_feedback` | Captured feedback items and their writes |
| `rename_project` / `describe_project` / `archive_project` | Project writes |
| `sync_status` / `sync_init` / `sync_pull` / `sync_commit` / `sync_push` | Git status and operations |
| `verify_available` / `last_verify` / `run_verify` | Run folio-verify and read the cached run |

Still not exposed: claims.

Out of scope: authentication, members and share links. This is a local
Git-backed workspace with no web client.
