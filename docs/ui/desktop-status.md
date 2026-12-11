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
| Checks | `/checks` | runs `folio-verify --format json` on demand and reads the cached run |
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

- Checks shell out to `folio-verify` when it is on PATH and parse a tolerant
  superset of its JSON. There is still no socket bridge, and the current Go tool
  is external to this repository; the parser is ready for the Rust rewrite.
- Search uses the shared `folio-search` crate: an in-process inverted index
  (title and body tokens, prefix matching, weighted ranking, snippets). The
  desktop rebuilds it when workspace files change, at most once per second;
  the CLI builds it per invocation, so both rank the same way.
- `folio-verify` runs are killed after 120 seconds and report a timeout.
- Git sync and verify run on blocking tasks, so a slow operation does not hold
  the IPC thread.
- `My work` only sees tickets whose assignee is set; neither ticket create nor
  edit can set an assignee yet.
