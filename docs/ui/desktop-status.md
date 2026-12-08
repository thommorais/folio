# Desktop implementation status

The desktop shell is a SolidJS app over the local Markdown backend. This page
tracks which designed surfaces are wired, so the next slice starts from facts.

## Wired

| Surface | Route | Data |
| --- | --- | --- |
| Workspace home | `/` | projects, entries, tickets, derived inbox |
| Inbox | `/inbox` | derived handoffs + open feedback, local read marks |
| My work | `/my-work` | tickets whose `assignee` matches the account |
| Knowledge | `/knowledge`, `/knowledge/:note` | notes, structured bug fields, create form |
| Checks | `/checks` | verify runs when a checks port exists; honest empty state otherwise |
| Project overview | `/projects/:project` | tickets, plans, entries, decisions |
| Tickets | `/projects/:project/tickets[/:ticket]` | tree, board and map views, detail, activity, history, writes, answer and status note |
| Plans | `/projects/:project/plans[/:plan]` | plans, step tickets and a create form |
| Docs | `/projects/:project/docs[/:doc]` | docs, reader with outline, body editing |
| Activity | `/projects/:project/activity` | entries and decisions, kind filters |
| Journal | `/projects/:project/journal[/:entry]` | journal entries, reader with outline |
| Decisions | `/projects/:project/decisions[/:number]` | ADRs grouped by status; accept, reject and deprecate |
| Interviews | `/projects/:project/interviews[/:interview]` | rooms with questions, options, thread, answer, skip and finish |
| Settings | `/projects/:project/settings` | rename, describe, archive, Git sync; local member and share-link notes |
| Command palette | `cmd+k` | workspace search across kinds |

The Tauri command surface behind these screens is listed in
`apps/desktop/README.md`.

## Not wired yet

| Surface | Gap |
| --- | --- |


| Checks | no verify bridge in Rust; fixtures only |

## Known backend limits

- No verify runs: `folio-verify` is a separate Go tool outside this repository,
  so the desktop keeps its honest Checks empty state until a bridge exists.
- No members or share links in the local workspace model.
- Current decision version history is only a counter; the history stays in Git.
- The desktop search builds an in-process inverted index (title and body
  tokens, prefix matching, weighted ranking, snippets). It rebuilds when the
  workspace files change on disk; the CLI's `folio search` still scans.
- Ticket status history exists as `TicketEvent`s and is exposed as
  `list_ticket_events`, but no screen renders the event timeline yet.
- `My work` only sees tickets whose assignee is set; the current ticket create
  and edit use cases cannot set an assignee.
