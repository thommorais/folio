# Desktop implementation status

The desktop shell is a SolidJS app over the local Markdown backend. This page
tracks which designed surfaces are wired, so the next slice starts from facts.

## Wired

| Surface | Route | Data |
| --- | --- | --- |
| Workspace home | `/` | projects, entries, tickets, derived inbox |
| Inbox | `/inbox` | derived handoffs + open feedback, local read marks |
| My work | `/my-work` | tickets whose `assignee` matches the account, else the workspace user |
| Knowledge | `/knowledge`, `/knowledge/:note` | notes, structured bug fields, create and inline edit |
| Checks | `/checks` | live `folio-verify` runs from any repository, `folio-review` reviews that wait for the human, and a run of the open workspace on demand |
| Project overview | `/projects/:project` | tickets, plans, entries, decisions |
| Tickets | `/projects/:project/tickets[/:ticket]` | tree, board (drag or status control), map (with connectors and path dimming), a read-only full page, detail with whole-subtree children, activity, history, writes, answer and status note |
| Plans | `/projects/:project/plans[/:plan]` | plans, create and edit, add step tickets |
| Docs | `/projects/:project/docs[/:doc]` | docs, reader with outline, body editing with a toolbar and `/` blocks, new doc |
| Activity | `/projects/:project/activity` | entries and decisions, kind, ticket and since filters |
| Log permalink | `/projects/:project/logs/:entry` | log, handoff or resolution with its ticket and neighbours |
| Journal | `/projects/:project/journal[/:entry]` | journal entries, reader with outline, new entry, tag and branch filters |
| Decisions | `/projects/:project/decisions[/:number]` | ADRs grouped by status, accept/reject/deprecate, revise with version snapshots |
| Interviews | `/projects/:project/interviews[/:interview]` | rooms with questions, options, thread, answer, skip and finish |
| Search | `/search?q=&kind=` | full results over the shared index, reachable from the palette |
| Shortcut sheet | `?` | implemented shortcuts and `g` navigation (`?` closes) |
| Recent | `/recent` | recent records across projects, linked to their record |
| Composer sheet | tickets `New` | title, body, priority, size, tags, note, parent chip and ⌘↵ |
| Settings | `/projects/:project/settings` | rename, describe, archive and Git sync |
| Command palette | `cmd+k` | workspace search across kinds plus navigation actions |

The Tauri command surface behind these screens is listed in
`apps/desktop/README.md`.

## Out of scope

There is no authentication, no member list and no public share links. This is a
local app over a Git-backed workspace; the repository is the only sharing path,
and there is no web client.

## Known backend limits

- `folio-verify` and `folio-review` send events to `verify.sock` in the
  `folio-desktop` folder of the user config directory. `FOLIO_DESKTOP_CONFIG_DIR`
  changes the folder. The app shows only events that arrive while it is open,
  keeps the newest 50 runs in memory and stores none of them.
- "Run checks" starts `folio-verify` from PATH, and the run shows live like any
  other. If its events do not reach the app, the run appears from its JSON report
  when it finishes. The `run_id` in the report stops the same run from showing
  twice, so install the CLI and the app from the same version.
- A toast reports each run that ends while the app is open. Its "Report" button
  opens the run at `/checks?run=<id>`.
- Search uses the shared `folio-search` crate: an in-process inverted index
  (title and body tokens, prefix matching, weighted ranking, snippets). The
  desktop rebuilds it when workspace files change, at most once per second;
  the CLI builds it per invocation, so both rank the same way.
- A run that "Run checks" starts is stopped after 120 seconds and reports a
  timeout. Live runs keep the limits of the command that started them.
- Git sync and verify run on blocking tasks, so a slow operation does not hold
  the IPC thread.
- An interview without a ticket has nothing to resolve, so its Finish button
  only closes it and proposes no decisions.
- `My work` shows only tickets whose assignee matches your user name. "Assign to
  me" on a ticket writes that name.
- A due date is a calendar day. It is stored as midnight UTC and shown in UTC, so
  every time zone shows the same day.
