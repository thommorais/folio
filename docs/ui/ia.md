# Information architecture

Deliverable 1. The canvas frames named here live in `folio-redesign.pen`, page `Wireframes`. Components live on page `Components`.

## Shell

```
┌ Sidebar (248, rail 56 with cmd+\) ┬ Content ─────────────────────────────┬ Context rail (240, toggle) ┐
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

Breakpoints: 4 zones at 1440 and up. From 1024 to 1439 the rail becomes an overlay. From 768 to 1023 the sidebar is a rail and list and detail are separate pages. Below 768 there is a bottom tab bar (Inbox, Tickets, Docs, Search, More) and one column.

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
| Empty, loading, error, gone, web checks | `States 1440` |
| Phone | `Mobile Inbox 390`, `Mobile Tickets 390`, `Mobile Ticket 390` |
| Workspace home | `Home 1440` |
| My work | `My Work 1440` |
| Project settings | `Settings 1440` |
| Feedback | `Feedback 1440` |
| Interview | `Interview 1440` |
| Command palette | `Command Palette 1440` |
| Shortcut sheet | `Shortcut Sheet 1440` |

| Laptop | `Tickets Workspace 1024` |
| Phone, read and answer | `Mobile Doc 390`, `Mobile Interview 390` |
| Journal list, entry | `Journal 1440`, `Journal Entry 1440` |
| Log permalink | `Log Permalink 1440` |
| Checks list and run (desktop) | `Checks Run 1440 (desktop)` |
| Search | `Search 1440` |
| Create composer | `Composer Sheet 1440` |
| Login | `Login 1440` |
| Public share | `Share Page 1440` |
| Ticket Children tab | `Ticket Children Tab 1440` |
| Doc read view | `Doc Page Reading 1440` |
| Full-page ticket, viewer role | `Ticket Full Page · Viewer 1440` |

Page `Page States`, frame `States Matrix`: every page × Empty, Loading, Error and one page-specific variant. The rows are Home, Inbox, My work, Overview, Tickets, Plans, Docs, Activity, Journal, Decisions, Feedback, Knowledge, Checks, Search and Settings, followed by two rows for missing records and a row for live updates and write feedback. Each cell is an instance of the `Page Cell` component.

Not drawn: client and domain index pages (rarely seen; the domain switcher replaces them), Recent as its own page (it lives in the palette's empty state), and the inline property popovers.

Feedback, Interview and Checks show layout with field labels only: the seed has no feedback items, no interview records, and verify runs never come from the seed. The `n` key for editing the status note is a proposal; the brief's keymap does not list it.
