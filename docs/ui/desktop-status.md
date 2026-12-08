# Desktop implementation status

The desktop shell is a SolidJS app over the local Markdown backend. This page
tracks which designed surfaces are wired, so the next slice starts from facts.

## Wired

| Surface | Route | Data |
| --- | --- | --- |
| Workspace home | `/` | projects, entries, tickets, derived inbox |
| Inbox | `/inbox` | derived handoffs + open feedback, local read marks |
| My work | `/my-work` | tickets whose `assignee` matches the account |
| Knowledge | `/knowledge`, `/knowledge/:note` | workspace notes, structured bug fields |
| Checks | `/checks` | verify runs when a checks port exists; honest empty state otherwise |
| Project overview | `/projects/:project` | tickets, plans, entries, decisions |
| Tickets | `/projects/:project/tickets[/:ticket]` | tree, detail, activity, ticket writes |
| Plans | `/projects/:project/plans[/:plan]` | plans and their step tickets |
| Docs | `/projects/:project/docs[/:doc]` | docs, reader with outline |
| Activity | `/projects/:project/activity` | entries and decisions, kind filters |
| Journal | `/projects/:project/journal[/:entry]` | journal entries, reader with outline |
| Decisions | `/projects/:project/decisions[/:number]` | ADRs grouped by status |
| Command palette | `cmd+k` | workspace search across kinds |

The Tauri command surface behind these screens is listed in
`apps/desktop/README.md`.

## Not wired yet

| Surface | Gap |
| --- | --- |
| Feedback | read port exists; the screen is still a placeholder |
| Interview | no desktop-core domain or port; all use cases exist in Rust |
| Settings | needs member, share-link and project update commands |
| Board and map | ticket views are still disabled in the tree toolbar |
| Doc editor | reads docs; `replace_entry` needs a command and an editor |
| Plan, decision, knowledge authoring | Rust use cases exist; no commands or ports |
| Ticket detail tabs | Docs, Plans and Decisions tabs are missing |
| Checks | no verify bridge in Rust; fixtures only |
| Sync | `folio-adapter-git` is not in the desktop composition root |

## Known backend limits

- No verify runs, members, share links or interviews in the desktop command
  surface.
- Search is an in-memory scan, not FTS5; it is fine for local workspaces and
  needs an index before it becomes a palette path for large ones.
- Ticket status history exists as `TicketEvent`s and is exposed as
  `list_ticket_events`, but no screen renders the event timeline yet.
- `My work` only sees tickets whose assignee is set; the current ticket create
  and edit use cases cannot set an assignee.
