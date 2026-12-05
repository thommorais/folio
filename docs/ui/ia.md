# Information architecture

Deliverable 1. The canvas frames named here live in `folio-redesign.pen`, page `Wireframes`. Components live on page `Components`.

## Shell

```
┌ Sidebar (248, rail 76 with cmd+\) ┬ Content ─────────────────────────────┬ Context rail (240, toggle) ┐
│ ● ● ●       ▣  ←  →   (titlebar)  │ pane headers are drag regions        │                            │
│ ‹client› / ‹domain›  switcher     │ list, record or page                 │ siblings, relations,       │
│ Search or jump  ⌘K                │                                      │ outline, copy actions      │
│ Inbox · My work · Recent          │                                      │                            │
│ Projects                          │                                      │                            │
│   ▾ folio                         │                                      │                            │
│     Overview Tickets Plans Docs   │                                      │                            │
│     Activity Journal Decisions    │                                      │                            │
│     Feedback                      │                                      │                            │
│   ▸ Welligence Web  ▸ Scenarios   │                                      │                            │
│ Knowledge · Checks                │                                      │                            │
│ user · theme                      │                                      │                            │
└───────────────────────────────────┴──────────────────────────────────────┴────────────────────────────┘
```

Settings opens from the project name's menu in the sidebar, not as a daily section.

Platform: the desktop app (Wails, macOS). No browser chrome: the window has a custom titlebar inside the sidebar, with the traffic lights, a sidebar toggle and native back/forward (`cmd+[`, `cmd+]`). The top row of every pane is a drag region. Screens without a sidebar (Login, Interview) carry the traffic lights in their own header.

Window widths: 4 zones (sidebar, list, detail, context rail) at 1440 and up. From the 1000px minimum to 1439 the context rail becomes an overlay and tree rows drop progress and tags (`Tickets Workspace 1024 (narrow window)`). `cmd+\` collapses the sidebar to the 76px rail at any width.

Desktop-only details: the Inbox unread count drives the dock badge; read marks persist in the native KV store; external links open in the system browser; the macOS app menu (File, Edit, View, Go) repeats the main shortcuts. Checks are live from `folio-verify` over the local socket.

Phone and the public share page are parked on page `Parked: web and phone`.

## Routes, old to new

| Old | New | Change |
| --- | --- | --- |
| `/` (redirects to the last project) | `/` workspace home | Stops redirecting. Shows the Inbox groups and a cross-project digest |
| `/needs-you` | `/inbox` | Redirect |
| — | `/my` | New. Tickets assigned to me, grouped by status |
| — | `/search?q=&kind=` | New. Full results; the palette stays the fast path |
| `/$client/$domain/$slug` (redirects to `/work`) | `/$client/$domain/$slug` Overview | Renders Overview. `/work` redirects here |
| `/tickets` | `/tickets?view=list\|board\|map&group=…` | Same route, adds view and group params |
| `/tickets/$ticket` | `/tickets/$ticket?tab=…` | Same route, adds tab param. Ancestry loads from `parentId` |
| `/journal` (journal and docs mixed) | `/journal` | Journal only |
| `/journal/$entry` where kind is doc | `/docs/$slug` | Redirect |
| — | `/docs`, `/docs/$slug` | New |
| `/logs` | `/activity?kind=log` | Redirect |
| — | `/activity?kind=&ticket=&plan=&since=&until=` | New, merged feed |
| `/logs/$log` | `/logs/$log` | Kept as the log permalink |
| — | `/settings` | New. Members, share links, danger zone |
| `/plans`, `/decisions`, `/feedback`, `/interview/$ticket`, `/knowledge`, `/checks`, `/share/$token`, `/login` | unchanged | |

## Screen inventory

| Surface | Frame |
| --- | --- |
| Shell | `Sidebar` component, used in every desktop frame |
| Tickets list + ticket detail with activity | `Tickets Workspace 1440` |
| Tickets board | `Tickets Board 1440` |
| Tickets map (wayfinder) | `Tickets Map 1440` |
| Inbox | `Inbox 1440` |
| Project overview | `Project Overview 1440 (scroll)` |
| Docs index | `Docs Index 1440` |
| Doc page, editing | `Doc Page Editing 1440` |
| Activity feed | `Activity Feed 1440` |
| Plans | `Plans 1440` |
| Decisions | `Decisions 1440` |
| Knowledge | `Knowledge 1440` |
| Loading, error, gone (generic) | `States 1440` |
| Workspace home | `Home 1440` |
| My work | `My Work 1440` |
| Project settings | `Settings 1440` |
| Feedback | `Feedback 1440` |
| Interview | `Interview 1440` |
| Command palette | `Command Palette 1440` |
| Shortcut sheet | `Shortcut Sheet 1440` |

| Narrow window | `Tickets Workspace 1024 (narrow window)` |
| Journal list, entry | `Journal 1440`, `Journal Entry 1440` |
| Log permalink | `Log Permalink 1440` |
| Checks list and run (desktop) | `Checks Run 1440 (desktop)` |
| Search | `Search 1440` |
| Create composer | `Composer Sheet 1440` |
| Login | `Login 1440` |
| Ticket Children tab | `Ticket Children Tab 1440` |
| Doc read view | `Doc Page Reading 1440` |
| Full-page ticket, viewer role | `Ticket Full Page · Viewer 1440` |

Page `Page States`, frame `States Matrix`: every page × Empty, Loading, Error and one page-specific variant. The rows are Home, Inbox, My work, Overview, Tickets, Plans, Docs, Activity, Journal, Decisions, Feedback, Knowledge, Checks, Search and Settings, followed by two rows for missing records and a row for live updates and write feedback. Each cell is an instance of the `Page Cell` component.

Not drawn: client and domain index pages (rarely seen; the domain switcher replaces them), Recent as its own page (it lives in the palette's empty state), and the inline property popovers.

Feedback, Interview and Checks show layout with field labels only: the seed has no feedback items, no interview records, and verify runs never come from the seed. The `n` key for editing the status note is a proposal; the brief's keymap does not list it.
