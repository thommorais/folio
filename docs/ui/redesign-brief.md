# folio — UI redesign brief

> A self-contained prompt for the product designer / front-end agent who will
> redesign folio's interface for desktop and web. Read this whole document
> before proposing anything. It describes the product, the exact domain model,
> every surface that exists today, what is broken, the direction to take, and
> what you must deliver.

---

## 0. Your role

You are the lead product designer and front-end engineer for **folio**, a
workspace where coding agents do the work and developers review, steer and
recover the context. You are redesigning the interface, not just reskinning it.

The redesign has to solve four concrete complaints from the person who uses it
daily:

1. Nested tickets are hard to navigate. You cannot see the shape of a work
   tree, you lose your place, and going back up is guesswork.
2. Logs are hard to view. They are buried under the ticket, untitled, and
   disconnected from the work they describe.
3. Docs are hard to view. There is no docs surface at all in the UI; docs are
   mixed into a Journal list, and nothing in the UI can create or edit one.
4. It is hard to get a real sense of the state of the work. The project page is
   a stack of stat cards, not an answer to "where are we, what changed, what
   needs me, what is the agent doing".

The target feel is a **Linear + Notion** synthesis:

- **Linear** for the work: speed, keyboard-first navigation, a persistent
  sidebar, dense issue rows, a command palette, a focused record view with a
  timeline, and views you can save.
- **Notion** for the knowledge: real pages for docs, a calm writing surface,
  inline structure (headings, lists, code, callouts), breadcrumbs, and the
  sense that a page is a place you can return to and edit.
- **Neither, but essential**: an inbox for agent output. folio is not a tracker
  that humans fill in — a coding agent writes most of the content. The UI must
  make agent handoffs, interviews, verify runs and "needs your input" the
  first-class citizens they are.

Non-goals: a Jira clone, a chat app, a generic Notion clone, a marketing site,
sprints/burndown theatre, multiplayer presence, a second backend.

---

## 1. The product in sixty seconds

folio is the shared channel between developers and their coding agents. One Go
core owns the domain and use cases; a PocketBase instance stores records, runs
auth and serves the REST API. A CLI (`folio`, with a Claude Code plugin), a
desktop app and a web app all mount the same rules; the CLI is how the agent
writes.

A person signs in, opens a project, and sees the work the agent has been doing:
tickets (units of work, arbitrarily nested), plans (stated intent, with tickets
as steps), work logs (what happened while a session ran, attached to one ticket
or plan), docs (durable knowledge, editable and kept current), journal entries
(the project narrative), ADRs (decisions with alternatives and consequences),
interviews (the agent grilling the human on a decision), feedback captured from
a site, and verify runs (the agent's own checks, desktop only).

Content is mostly **written by the agent**, on the human's behalf, through the
CLI. The human's job in the app is to **read, decide, correct, and point**. So
the central question every screen must answer is:

> What is the state of this work, what did the agent do, and what needs me now?

Today the app answers that question with a set of read-only index pages. The
redesign must turn it into a workspace.

### Who uses it

| Person | Context | Needs |
| --- | --- | --- |
| Developer (primary) | Desktop app all day, web/PWA on the move | See what the agent did, steer it, read docs, decide |
| Developer (secondary) | Browsing a shared link | Read one ticket or plan without an account |
| Agent | CLI, often headless | Write logs, handoffs, docs, plans; ask questions; resolve tickets |
| Teammate / client | Occasional | Understand progress, read decisions and docs |

The human usually has **one client and one domain** and several projects. Do not
make them walk a three-level org chart to reach their work.

---

## 2. Domain model you must respect

Everything below is enforced by the backend. The UI cannot invent fields,
relationships or history that are not here.

### 2.1 Tenancy

```
Client  (company or person)
└── Domain  (a roster + a namespace; membership lives here)
    └── Project  (the unit of work and of tenancy)
        ├── Ticket        (tree; may contain child tickets)
        ├── Plan          (optionally attached to a ticket)
        ├── Entry         (journal | doc | log | resolution | handoff)
        ├── Decision/ADR  (optionally attached to a ticket or interview)
        ├── Interview     (one per ticket at a time, for grilling tickets)
        ├── FeedbackItem  (captured from a page, optionally linked to a ticket)
        └── ShareLink     (public read-only ticket or plan)
```

**Roles** are `owner`, `editor`, `viewer`. They live on the domain roster (and
a project can also carry members in the API). `owner` and `editor` can write;
`owner` can admin. A project always keeps at least one owner.

**Knowledge** is deliberately outside tenancy: any signed-in user reads and
writes all of it. Its optional `project_id` records where it was learned, not
who may see it.

**Slug uniqueness**: a project slug is unique only within its domain; ticket,
doc and entry slugs are unique per project; knowledge slugs are global. A
project's ref is `client/domain/slug` (two slashes, URL-encoded as one
segment).

### 2.2 Ticket

The central record. Flat fields, plus a parent link that makes an arbitrary
tree.

| Field | Type / values | Notes |
| --- | --- | --- |
| `id`, `slug` | string | Slug derived from title, unique per project |
| `title`, `body` | string, markdown | |
| `status` | `open`, `in_progress`, `blocked`, `pending`, `done`, `cancelled` | `done` and `cancelled` are terminal; cancelled cannot reopen |
| `priority` | `low`, `medium`, `high` | |
| `size` | `1`, `2`, `3`, `5`, `8`, or unset | Used with priority to rank value/effort |
| `assignee` | user id | UI must resolve against the domain roster |
| `tags` | string[] | Closed vocabulary in the CLI; the API stores anything |
| `position` | int | Manual order within a list |
| `dueDate` | date | |
| `wayfinder` | `map`, `research`, `prototype`, `grilling`, `task`, or unset | A field, not a tag. Unset means ordinary work; `map` is a map; the other four are decision tickets that close only with an answer |
| `externalRef` | string | Same work in another tracker |
| `note` + `noteAt` | one line, max 200 chars, server-stamped | "Where the work stands now". The most valuable single field on the page |
| `resolution` + `resolutionEntry` | one-line answer + entry id | What closed a decision ticket |
| `parentId` | ticket id | Arbitrary nesting |
| `childCount` | number | Derived |
| `dependsOn` / `relatedTo` | ticket ids | Derived link rows |
| `blocked` | bool | Derived from *open* blockers; never stored |
| `archived` | bool | Hides from lists, brief, frontier and search; `get` still works |
| `progress` | `{ total, done }` | Derived from direct children; cancelled excluded |
| `createdBy`, `createdAt`, `updatedAt` | | `createdBy` is the human account the CLI authenticated as — there is no separate agent identity |

Wayfinder semantics that the UI must expose:

- A **map** ticket has `wayfinder: "map"`; its children are decision tickets.
  The useful view is the frontier: **takeable / blocked / claimed**, plus
  **decisions so far** and **out of scope**.
- A **grilling** ticket runs an interview: the agent asks rounds of questions,
  the human answers, and finishing proposes ADRs for durable answers.
- A decision ticket closes only through "record the answer" (`resolution`),
  not by flipping status alone.

### 2.3 Plan

| Field | Notes |
| --- | --- |
| `projectId` | |
| `ticketId` | Optional. A plan either hangs off a ticket or sits loose under the project |
| `title`, `goal` | `goal` is markdown intent |
| `status` | `draft`, `active`, `done`, `abandoned` |
| `tags` | |
| `progress` | Derived from its tickets (its steps), cancelled excluded |

A ticket created under a plan inherits the plan's `ticketId`. Deleting a plan
detaches its tickets.

### 2.4 Entry — one table, five kinds

This is the source of most of the UI's confusion. All five kinds share the same
record shape and are fetched from the same endpoints.

| Kind | Meaning | Addressed by | Lives where |
| --- | --- | --- | --- |
| `journal` | Project narrative: what happened, newest first | slug | Project |
| `doc` | Durable knowledge meant to be edited and kept current | slug | Project, optionally under a ticket |
| `log` | What a session did, attached to one ticket or plan | id | Ticket or plan |
| `handoff` | End-of-session briefing so the next session can resume | id | Ticket |
| `resolution` | The detailed reasoning behind a ticket's answer | id | Ticket |

Common fields: `id`, `kind`, `projectId`, optional `issueId`, optional
`planId`, `slug`, `title` (required for journal/doc, usually empty for logs),
`body` (markdown), `branch`, `pr`, `externalRef`, `tags`, `createdBy`,
`createdAt`, `updatedAt`.

Rules worth showing in the UI:

- Only `journal` and `doc` are addressable by slug and listed on their own.
- A log belongs to exactly one ticket **or** one plan.
- Deleting a ticket detaches its plans, journal, docs and logs instead of
  destroying them.
- Editing moves `updatedAt`, never `createdAt`.
- Logs are written by `folio worklog write "<what happened>" --ticket <id>` and
  usually have no title.
- Handoffs are written by `folio stop <ticket> -` when a session ends.
- Resolutions are written by `folio ticket resolve <id> "<answer>" --detail -`.

### 2.5 Decision (ADR)

MADR-shaped, numbered per project, `ref` renders as `ADR-0007`.

| Field | Notes |
| --- | --- |
| `number`, `ref`, `status` | `proposed`, `accepted`, `rejected`, `deprecated`, `superseded` |
| `version` | Every change adds a version |
| `content` | `title`, `context`, `drivers[]`, `options[]` (key, text, pros[], cons[]), `chosen`, `outcome`, `why`, `positive[]`, `negative[]`, `links[]` |
| `issueId` | Optional ticket |
| `interviewId` + `questionId` | Set when an interview proposes it |
| `supersedes` / `supersededBy` | Replacement chain |
| `decidedAt`, `createdBy`, `createdAt`, `updatedAt` | |

Only a `proposed` ADR can be edited. Accept/reject/deprecate is done by its
creator. `/versions` returns the full history oldest first — the one place in
the product with real version history.

### 2.6 Knowledge

A global note. Optional project label, tags, and optional bug-writeup fields:
`symptom`, `errors[]` (verbatim error texts), `cause`, `fix`, `verification`,
`source`. A snippet is the same record with those empty. Today the UI renders
only the title, tags and body — the structured fields are invisible.

### 2.7 Feedback

Captured comments/docs from a host+page. Items have `kind` (`thread` or `doc`),
`status` (`open`, `resolved`, `dismissed`), `summary`, `messages[]`,
`corrections[]`, optional `issueId`. The list groups by page.

### 2.8 Interview

Per ticket. Has `topic`, `note`, `terms[]`, `questions[]` (round, deps, title,
body, options with recommendations, status `open|answered|deferred|reopened`,
answer, explore rows, thread), `agentStatus` (`waiting` or `working`),
`agentSince`, `handled`, `finishedAt`. The current UI is a three-column grilling
room. Treat this as a specialised decision surface, not the main navigation.

### 2.9 Verify run (desktop only)

Runs from `folio-verify` reach the desktop app over a local socket, not the
REST API. Each run has `repo`, `path`, `goal`, timestamps, `checks[]` (state
`pass|fail|running|pending|unfinished|skipped|not_configured`, command, source,
output, duration), `judgments[]`, and flags `finished`/`failed`/`lost`. The web
app has no runs; it should say so, not render an empty list.

### 2.10 Needs you

A derived, cross-project feed of five things:

- an interview with open questions,
- a handoff on a non-terminal ticket (a `failed` outcome is marked),
- an open feedback item,
- a failed verify run,
- a review waiting on a human decision (`awaiting_human` or `needs_human`).

Verify runs and reviews arrive from the desktop socket; the web app has neither.
Read state is local (desktop `KVStore`, nothing on web). The desktop dock badge
shows the unread count. There is no server-side notification, watcher, mention,
comment or email system. Do not design one unless you flag it as a backend
proposal.

### 2.11 What does not exist (important)

- No status-change history or audit log. You can show the current status and the
  entries' timestamps, but you cannot reconstruct "moved to in_progress at
  14:02" — unless you propose an additive backend feature.
- No distinction between agent and human authorship. `createdBy` is the account
  the CLI authenticated as. Represent agent activity through *kinds* (handoff,
  log, resolution, interview, verify run), never through a bot avatar or a fake
  presence.
- No comments on tickets or docs. Feedback is a separate product-facing capture.
- No doc hierarchy, doc-to-doc links, or backlinks. Docs can only attach to a
  ticket or the project.
- No presence, typing indicators, mentions or notifications.
- No offline editing. Realtime is PocketBase subscriptions; a dropped socket
  shows "Reconnecting…".
- No saved views on the server. Today filters live in the URL (nuqs) and each
  client remembers the last filters per list in browser storage.

---

## 3. The UI that exists today

### 3.1 Stack

| Layer | Choice |
| --- | --- |
| Shared UI | `packages/folio-ui` — React 19, TanStack Router (file routes), TypeScript strict |
| Styling | Tailwind CSS v4 with CSS-first `@theme`; design system `@journ/bloom` (0.3.2) |
| State/data | PocketBase SDK + live subscriptions; hooks per entity; nuqs for URL filter state |
| Markdown | `react-markdown` + `remark-gfm` + Shiki code blocks |
| Motion | `motion`, plus a `Flash` component for live row updates |
| Icons | `lucide-react` |
| Desktop | Wails v3: the same `folio-ui` in a webview + Go bridge for verify runs, dock badge, read marks, native history |
| Web | Vite SPA + PWA service worker; same UI, no native bridges |
| Tests | Vitest + Testing Library (component and page tests) |

Both apps import the same router and container. **Design one interface with
platform-aware details, not two apps.**

### 3.2 Route map

```
/login
/share/$token                     public read-only share

/                                 clients index (redirects to last project)
/knowledge  /knowledge/$note
/needs-you
/checks  /checks/$run             desktop data, web empty state

/$client
/$client/$domain
/$client/$domain/$slug            project layout + tabs
  /work                           landing (redirect target; not a tab)
  /tickets  /tickets/$ticket
  /plans    /plans/$plan
  /journal  /journal/$entry       journal + docs mixed
  /logs     /logs/$log            work logs only
  /decisions  /decisions/$number
  /feedback
  /interview/$ticket              outside the project tab nav
```

### 3.3 Screen-by-screen inventory

**Login.** Split screen. Left: topographic generative art, "folio", a quote.
Right: email/password, "Continue".

**Clients index (`/`).** Centered greeting ("Good morning, Thom"), a rotating
"insight" ticker built from loaded lists, then client cards in a 2-column grid.
If a last-used project is stored, the route redirects there before rendering —
so regular users rarely see this page at all.

**Client page.** Name, description, domain cards.

**Domain page.** Name, description, read-only member roster (badges with role),
project cards. Redirects to the only project when there is exactly one.

**Project layout.** A 70px sticky header (logo, desktop history arrows, search
button, connection status, Needs you, Checks, Knowledge, user menu). Needs you
and Checks appear only when the desktop bridge supplies runs. Breadcrumbs
(home / client / domain / project / section / leaf) render in a `max-w-5xl`
column. Project tabs: Tickets, Plans, Journal, Logs, Decisions, Feedback — six
tabs, with no "Overview". A fixed generative "ChaoticCircles" artwork sits
behind every project page.

**Work (`/work`).** The real project landing, reachable only by the redirect
from the project root. Four stacked sections:

1. Summary: four stat cards (done last 30 days, in progress, open, logs last 30
   days), a 12-week "tickets done per week" bar chart, and a status-breakdown
   bar + legend.
2. Needs your input: non-terminal tickets that are `pending`, are decision
   wayfinders (`research`, `prototype`, `grilling`), or carry the `decision` tag.
3. Last log: a single entry preview.
4. Handoffs: live handoffs with a "Copy resume" command.

**Tickets list.** Filter bar (search, status, priority, tags, archived, sort),
then a bordered tree. Root rows load immediately; expanding a row fetches that
parent's children on demand. Guides and an elbow connector draw the hierarchy at
22px per level. Rows show priority icon, status icon, title, child count, tags,
date. A `+` opens a sheet to create a ticket (title, body, priority, size).
Filtered results render a flat tree with "context rows" for ancestors.

**Ticket detail.** Parent line (immediate parent only), title, copy-id, menu
(edit / archive / delete / share), status menu (with the legal transitions and
refusals), "Record the answer" for decision tickets, priority, archived and
wayfinder badges, external ref, tags, the one-line note, rendered body, the
resolution block, and a "waits on N" line. Then, in order: the map frontier
(only for `wayfinder === "map"`: a graph plus takeable/blocked/claimed groups
and decisions/out-of-scope ledgers), direct child tickets, plans (titles and
status — **not links**), and the work log (logs only, rendered body + date).

There is no activity timeline, no docs, no journal, no decisions, no interview
entry point, no descendants beyond the immediate children, and no way to see
which ancestors a ticket sits under.

**Plans list.** Filter bar; grouped by parent (ticket, plan, or none); rows with
title, status, goal preview, tags.

**Plan detail.** Parent line, title, share, status, updated date, progress,
ticket ref, tags, goal markdown, steps (tickets) list, work log.

**Journal list.** Filter bar (kind journal/doc, ticket, tags, search, sort).
Rows show title, kind badge, date, body preview, branch/PR/ref/tags. This is
the **only browsable list** where docs appear, and they appear as one more row
type.

**Journal entry detail.** Title, kind, slug, date, branch/PR/ref/tags, "under
<ticket>", body. Read-only.

**Logs list.** Filter bar (ticket, plan, search, sort). Rows are untitled: a
three-line body preview, date, target title, branch. Search is applied
client-side to the body. No day grouping, no kind, no author.

**Log detail.** Heading "Log, <date>" (no title), branch/PR/ref/tags, "under
<ticket or plan>", body. Read-only. URL uses the entry id.

**Decisions list.** Four clickable summary cards (proposed, accepted, retired,
rejected), a search + status filter, and a table (ADR ref, title, status,
ticket, date, version). Opening a decision is URL-driven (`/decisions/7`) and
shows a sheet with the full MADR content and versions.

**Feedback list.** Grouped by host + page; each item shows summary, kind badge,
status, author, date, reply count, an "Open ticket" link and a "Create ticket"
action.

**Knowledge list / note.** Search and a compact list. The note page shows title,
slug, date, tags and body — **not** the structured bug-writeup fields.

**Needs you.** A flat list of five kinds with kind badge, unread dot, title,
preview, project name, relative time. Desktop badges the dock. Opening marks
read locally.

**Checks list / run.** Desktop only. Runs with outcome badges; a run page shows
measured checks (command, source, output on failure) and judgments.

**Interview.** Three columns: question nav (rounds, status, staged pins) /
question card (options, recommendation, explore table, answer composer) /
discussion thread. Footer stages answers and sends; `mod+enter` sends. Header
shows agent working/waiting and "settled N of M".

**Share page.** Public read-only view of one ticket brief or plan + tickets,
with a "Shared with …" label, no auth, no app chrome.

**Search modal.** `cmd+K`. One input; results grouped by kind (shortcuts,
domains, projects, tickets, plans, docs, journal, decisions, knowledge) and
ranked by FTS5. Supports pasting an app URL to jump. There are no filters, no
recent items, no create actions, and the only shortcut is "View clients".

### 3.4 Existing visual language

- Warm off-white canvas (`hsl(0 0% 100%)`) with `hsl(45 5% 85%)` hairlines and a
  warm-tinted card (`hsl(45 18% 96%)`).
- Hedvig Letters Sans for UI, Hedvig Letters Serif for display headings
  ("Welcome", page titles, big numbers), monospace for slugs, branches, refs.
- Mostly 1px borders and square-ish corners (`--radius: 0.5rem`, used sparingly).
- Uppercase, letter-spaced micro-labels (`text-xs tracking-widest uppercase`)
  for section headers.
- Sparse color: status icons, amber/red/sky/indigo accents; destructive in red.
- Generative art: topographic lines on login, "chaotic circles" behind project
  pages; the circles encode ticket complexity.
- Bloom primitives already cover a lot: `sidebar`, `nav-bar`, `data-table`,
  `command-palette`, `composer`, `markdown`, `sheet`, `drawer`, `dialog`,
  `context-menu`, `dropdown-menu`, `list-row`, `page-header`, `breadcrumbs`,
  `badge`, `chip`, `combobox`, `avatar`, `card`, `empty-state`, `skeleton`,
  `progress`, `toast`, `message`, `scroll-area`.

---

## 4. Diagnosis: why it is hard today

Each item below is a design problem with evidence in the current UI. Fix the
cause, not the symptom.

### 4.1 Nested tickets have no stable shape

- The tree is assembled **one request per expanded level**. Collapse state is
  local component state, so it resets on navigation, refresh and back/forward.
- There is no "expand all", no full-tree view, no depth indicator, and no
  summary of a subtree other than `childCount`.
- On the ticket page you get **direct children only**. Grandchildren are
  invisible. The only ancestor shown is the immediate parent (`ParentLine`), so
  a ticket four levels deep has no context.
- Breadcrumbs follow the URL (project → section → ticket), not the ticket
  hierarchy; they cannot answer "where in the tree am I".
- The tree's 22px-per-level indent and borders consume the column quickly on
  laptops and phones; there is no mobile-specific tree treatment.
- Plans on a ticket are listed but not clickable — a dead end.
- `dependsOn` blockers are only a "waits on N" count. There is no way to see
  which tickets block which, except inside the map graph.

### 4.2 Logs are a graveyard

- Logs live at the very bottom of the ticket page, after children and plans.
- The project Logs page shows untitled body snippets. You cannot scan it for
  "what happened on the auth ticket"; there is no grouping by day or by ticket,
  no author and no kind. Handoffs and resolutions never appear there at all,
  because the page filters to kind `log`.
- Search over logs is done in the browser after fetching, so it disagrees with
  the server's FTS search.
- A log's detail page is titled by its date. No title, no permalink affordance,
  no edit, no "this is the handoff" signal.
- Handoffs and resolutions are logs' siblings in the same table but appear in
  completely different places (a section on `/work`, a block on the ticket).

### 4.3 Docs do not exist as a surface

- There is no docs route, no docs list, no docs editor, no create button.
- Docs appear only as a badge inside the Journal list, mixed with journal entries
  under a kind filter.
- The ticket brief endpoint already returns the ticket's docs; the ticket page
  ignores them.
- The knowledge note page hides the structured fields the API carefully stores
  (symptom, errors, cause, fix, verification, source) — the very fields that
  make a bug note useful.
- Writing is lopsided. A human can create tickets, edit a ticket's title, body,
  priority and size, change status, record an answer, archive/delete, create
  share links, and revise or accept an ADR. They **cannot** create or edit a
  plan, doc, journal entry, log, handoff, knowledge note, member or project
  setting without the CLI. For a "shared channel" this is backwards.

### 4.4 The state of the work is not visible

- Project "Work" is a dashboard of aggregates: counts, a bar chart, a
  status split. It tells you *how many*, never *what*.
- There is no chronological activity view that merges logs, handoffs,
  resolutions, journal entries, new docs and decisions into one story.
- The one-line ticket note — explicitly designed to say "where the work stands
  now" — appears on the ticket page and the tickets list, but not in Work,
  search results, Needs you or the activity surfaces, which is exactly where it
  would be most useful.
- There is no "what changed since I last looked" boundary, no recent activity
  per project, no in-flight panel, no sense of which agent session is live.
- Needs you is a flat cross-project list. It does not group by project, cannot
  be triaged, and on web has no unread state at all.
- The only path to the overview is a redirect from the project root; the tab bar
  has no Overview entry. From Tickets you cannot get to Work without editing the
  URL.

### 4.5 Navigation is a corridor

- No persistent navigation. Every project is reached through client → domain →
  project cards, then six tabs, then a section, then a record.
- The home route redirects away to the last project, so there is no stable
  "home" to return to.
- Knowledge, Checks and Needs you live in the top-right header, visually
  disconnected from projects.
- The two navigation aids (breadcrumbs, tabs) duplicate each other and neither
  shows the work tree.
- Search is the only way to move laterally, and it cannot filter or create.

### 4.6 Interaction debt

- Keyboard support is limited to arrows over `[data-row]`, `cmd+K`,
  `meta+[`/`meta+]` (desktop), and `mod+enter` in an interview. There is no
  shortcut sheet, no `c` to create, no `g` navigation, no escape-to-parent.
- Create/edit sheets cover only title/body/priority/size. Assignee, due date,
  tags, parent, dependencies and wayfinder cannot be set from the UI.
- The project's six tabs overflow on small screens and have no overflow menu.
- Errors are inline; loading is mostly `null` (blank) with occasional flashes of
  empty state. There is no skeleton system, though `skeleton` exists in Bloom.
- Live updates flash rows but there is no unread boundary or "new items" pill, so
  content can reorder under the pointer.

### 4.7 Visual noise

- The generative artwork sits behind every project page, competing with text.
- Six stacked section treatments (tabs, stat cards, bordered lists, uppercase
  labels, eyebrows, dividers) have no single hierarchy.
- Everything is the same weight: page title, section title and row title are
  close in size; color is almost absent, so status is read from tiny icons.

---

## 5. Design direction

### 5.1 The thesis

**One canvas, three modes.**

1. **Scan** — a list/board/inbox where you find work fast (Linear).
2. **Focus** — one record with its state, its tree and its timeline (Linear +
   a document pane).
3. **Read/write** — a page for docs, journal, decisions and knowledge (Notion).

Everything else is a modifier on those three: filters, grouping, views,
keyboard, the command palette, the context rail.

### 5.2 Principles

1. **State before counts.** Any screen that answers "how is it going" must also
   answer "what is happening now". Prefer a feed of real entries over a chart.
2. **The tree is always legible.** At any point the user can see ancestors,
   siblings and descendants, and can move between them without losing place.
3. **One content type, one home.** Docs are pages. Logs are a timeline. Journal
   is a feed. Decisions are records. Interviews are a room. Stop mixing them in
   one list.
4. **Progressive density.** Dense by default for lists (Linear), comfortable for
   reading and writing (Notion). Offer a density toggle; never force 16px rows
   on a developer or 12px prose on a reader.
5. **The agent's voice is visible, not anthropomorphised.** Mark handoffs,
   questions, verify runs and "recorded by a session" with kind, time and
   provenance — not a fake bot avatar.
6. **Every action has a command.** Humans and agents share one vocabulary.
   Show the equivalent CLI (`folio ticket create …`) in empty states, on copy
   affordances, and in the command palette.
7. **Fast is a feature.** Optimistic status changes, prefetched detail, URL
   state, keyboard-first, no full-page spinners.
8. **Calm surfaces.** Hairlines, one accent per state, art confined to places
   where there is no text to read.

### 5.3 What to take from Linear

- Persistent left sidebar: workspace, inbox, projects, utilities.
- Dense rows with a strong primary line and quiet metadata.
- Keyboard-first: `cmd+K` palette, `g` then key navigation, `c` create,
  `escape` back, `?` shortcut sheet.
- Record view with a properties rail and a chronological activity feed.
- Saved/derived views over the same data (All, Active, Backlog, Done, My work).
- Peek/focus pattern: open a record over the list, then promote to full page.
- Subtle, fast motion; nothing bounces.

### 5.4 What to take from Notion

- A real page surface for docs and journal entries: title as content, generous
  measure, inline headings/lists/code/callouts, a small formatting toolbar.
- Breadcrumbs + a page outline (TOC) for long documents.
- A calm, warm paper-like canvas; the serif display face earns its place here.
- Slash-command insertion and `/`-triggered block menu (implemented as markdown
  insertion — see constraints).
- Nested "pages" feel for the project: docs grouped under the ticket they
  belong to, with a visible parent line and a way back to it.
- An empty page that invites writing rather than an empty table.

### 5.5 What not to do

- Do not add kanban-only thinking. The tree is the primary structure; a board is
  one view.
- Do not build a second editor data model. Bodies are markdown strings.
- Do not invent presence, typing, comments, mentions, notifications or audit
  history.
- Do not hide the CLI. This product is explicitly a channel between a human and
  an agent; the CLI is part of the UX.
- Do not turn the project overview into a BI dashboard. One compact health strip
  is enough; the rest is activity.

---

## 6. Target information architecture

### 6.1 Shell

```
┌──────────────────────┬────────────────────────────────────────────────┬───────────────┐
│ SIDEBAR              │ CONTENT                                        │ CONTEXT       │
│ 260 / 56 collapsed   │                                                │ (optional)    │
│                      │                                                │               │
│ [domain switcher]    │ Project › Tickets › OAuth callback   [⋯]       │ Properties    │
│ ⌘K search or jump    │ ──────────────────────────────────────────     │ Outline       │
│                      │                                                │ Relations     │
│ Inbox          (3)   │                                                │ Copy as…      │
│ My work              │         page / list / record                   │               │
│ Recent               │                                                │               │
│                      │                                                │               │
│ PROJECTS             │                                                │               │
│  ▾ Acme / Web        │                                                │               │
│    Overview          │                                                │               │
│    Tickets           │                                                │               │
│    Plans             │                                                │               │
│    Docs              │                                                │               │
│    Activity          │                                                │               │
│    Decisions         │                                                │               │
│    Feedback          │                                                │               │
│  ▸ Folio             │                                                │               │
│                      │                                                │               │
│ Knowledge            │                                                │               │
│ Checks               │                                                │               │
│                      │                                                │               │
│ [user] [theme]       │                                                │               │
└──────────────────────┴────────────────────────────────────────────────┴───────────────┘
```

- The sidebar is collapsible (`cmd+\`) and its width persists.
- Project groups expand to sections; the active section is a quiet filled row,
  not a colored pill.
- The sidebar is the primary navigation. Tabs inside a section are secondary
  (views), not another copy of the nav.
- The right rail is contextual (properties, outline, backlinks, related,
  activity summary) and toggleable. On narrow screens it becomes a sheet.

### 6.2 Navigation model

**Global (sidebar):**

1. **Inbox** — Needs you, grouped by project, with counts, unread marks, and
   quick actions (open, mark read, go to ticket/interview/run).
2. **My work** — tickets assigned to me across projects, grouped by status.
3. **Recent** — recently viewed tickets/docs/decisions (client-side, per device).
4. **Projects** — grouped by client/domain. Each project expands to Overview,
   Tickets, Plans, Docs, Activity, Decisions, Feedback.
5. **Knowledge** — global notes.
6. **Checks** — verify runs (desktop; web explains availability).

**Project level:**

- **Overview** — the answer to "where are we": Now strip, needs-you subset,
  activity digest since last visit, in-flight work, recent docs/decisions,
  subtree progress.
- **Tickets** — the tree, with views: List (grouped), Board, Map (for wayfinder
  maps), plus filters and a few local filter presets.
- **Plans** — grouped by parent, with progress.
- **Docs** — a real docs index and pages.
- **Activity** — unified feed of log / journal / handoff / resolution / doc /
  decision events across the project, filterable.
- **Decisions** — ADR register.
- **Feedback** — grouped by page.
- **Settings** — project meta, members, share links, danger zone (a new surface;
  the API already supports members and shares, the UI does not). Reachable from
  the project name menu in the sidebar rather than as a daily section.

**Ticket level:**

- Header: title, status, priority, size, assignee, tags, wayfinder, external
  ref, note, progress.
- Tabs or sections: **Overview** (body + properties), **Activity** (logs,
  handoffs, resolutions, journal mentions, child completions), **Children**
  (subtree), **Plans**, **Docs**, **Decisions**, **Interview** (when one
  exists).
- Ancestry strip: `Root › Phase 2 › Auth › OAuth callback` with sibling arrows
  and a "focus subtree" action.
- The direct children list should show nested descendants (expandable) and a
  roll-up progress, not just one level.

### 6.3 URL scheme (proposal)

Keep all existing URLs working; add redirects where the IA changes. Suggested
final scheme:

```
/                                   Workspace home (not a redirect)
/inbox                              Needs you
/my                                 My work
/search?q=&kind=                    Full search (palette is the fast path)
/knowledge · /knowledge/$note
/checks · /checks/$run

/$client
/$client/$domain
/$client/$domain/$slug              Project Overview (alias /work)
/$client/$domain/$slug/tickets?view=list|board|map&group=status|priority|assignee|parent&…
/$client/$domain/$slug/tickets/$ticket?tab=overview|activity|children|plans|docs|decisions
/$client/$domain/$slug/plans · /plans/$plan
/$client/$domain/$slug/docs · /docs/$slug          NEW
/$client/$domain/$slug/activity?kind=&ticket=&plan=&since=&until=   NEW (/logs redirects here)
/$client/$domain/$slug/logs/$log                    kept as the log permalink
/$client/$domain/$slug/journal · /journal/$entry    kept; label "Journal"
/$client/$domain/$slug/decisions · /decisions/$number
/$client/$domain/$slug/feedback
/$client/$domain/$slug/settings                    NEW
/$client/$domain/$slug/interview/$ticket
/share/$token
```

Ticket ancestry does **not** need to be in the URL (ticket slugs are unique per
project); render it from `parentId` and load the ancestor chain.

### 6.4 Screen specs

#### A. Inbox ("Needs you")

Purpose: triage what is waiting on a human, across projects.

- Group by kind or by project (toggle). Default: by project, then kind.
- Row: kind badge (Interview / Handoff / Feedback / Verify / Review), title,
  one-line preview, project, age, unread dot.
- A review row names the repository and carries the exact `folio-review decide`
  command; opening it focuses the review on the desktop.
- Interaction: open (navigates to the right destination), mark read, mark all
  read, filter kind. Keyboard: `j/k`, `enter`, `e` mark read.
- Show a "Nothing waits on you" empty state with the last activity digest.
- Desktop: same count feeds the dock badge. Web: persist read state locally.

#### B. Project Overview

A single vertical reading column (max ~900px) with:

1. **Now strip** — four compact tiles: In flight (count + names), Blocked (count
   + the top blocker), Waiting on you (count by kind), Last agent activity (what
   and when). Each tile links to a filtered view.
2. **Since your last visit** — a chronological digest (see 7.2). If no read
   marker exists, say "Recent activity".
3. **In flight** — rows for `in_progress` tickets with the note, last log age,
   assignee and a live-session hint (`agentStatus: working` on an interview, or
   a handoff newer than the ticket's `updatedAt`).
4. **Waiting on your input** — the interview/pending subset, with a direct
   "Answer" action.
5. **Recent docs and decisions** — 3–5 rows each, with kind, title, updated.
6. **Progress** — per-plan and per-top-level-ticket progress, quiet and small,
   not a chart wall. One sparkline for shipped-per-week is acceptable here, at
   most.

#### C. Tickets workspace

The core screen. Three-pane on wide screens, two-pane on laptops, single-pane on
mobile.

```
┌──────────────┬───────────────────────────────────────────────────────────────┐
│ TICKETS      │ OAuth callback rejects state on retry            [status ▾]   │
│              │                                                               │
│ Filters ▾    │ ← Auth › OAuth callback                  [Open full] [⋯]      │
│ View ▾       │ high · 3 · @ana · frontend bug · waits on 2                   │
│ Group ▾      │ "Provider retries the callback; state must survive."          │
│              │                                                               │
│ ▾ Auth       │ Overview │ Activity │ Children │ Docs │ Plans │ Decisions     │
│   ▸ Login    │ ───────────────────────────────────────────────────────────── │
│   ▾ OAuth    │                                                               │
│     callback │ (body / timeline / subtree / …)                               │
│     state    │                                                               │
│   • logout   │                                                               │
│ ▸ Billing    │                                                               │
│              │                                                               │
└──────────────┴───────────────────────────────────────────────────────────────┘
```

List requirements:

- Grouping: status (default), priority, assignee, parent, none. Group headers
  are sticky and collapsible.
- Nesting: rows show depth with an indent **and** a disclosure control. Expansion
  state persists per project (URL param or local store). Provide "Expand all" /
  "Collapse all".
- Row: disclosure, priority icon, status icon, title, one-line note preview,
  child count + progress, tags, assignee avatar, updated date. Hover reveals a
  quick status menu.
- Filtering: text, status, priority, tags (vocabulary-backed), assignee, archived,
  wayfinder, has-children, blocked. Chips with clear affordances. All state in
  the URL.
- Views: List, Board (grouped by status or assignee), Map (only for wayfinder
  maps; graph + frontier groups). Preserve filters across views.
- Empty state: "No tickets yet" + the CLI command + a create button.
- Keyboard: `j/k` move, `enter` open, `←/→` collapse/expand or parent/child,
  `x` select, `s` status, `c` create, `?` shortcuts.

Detail requirements:

- Header with an **ancestry strip**. Clicking an ancestor navigates; a chevron
  menu lists siblings. Show depth explicitly on deep tickets.
- Status control, priority, size, assignee, tags, due date, wayfinder,
  external ref, and the note are all editable in place (inline popovers), not
  buried in a form. The note is prominent — it is the "state of the work" line.
- Tabs (or an anchor nav) for Overview / Activity / Children / Docs / Plans /
  Decisions, plus Interview when one exists for the ticket.
- Overview: rendered body, then properties in a two-column definition list on
  wide screens; the resolution/answer block for decision tickets.
- Activity: unified timeline (see 7.2) for this ticket only.
- Children: a nested tree of the whole subtree, with progress roll-up and the
  frontier grouping when the ticket is a map.
- Docs: the ticket's docs, with an inline "New doc" affordance.
- Plans: clickable, with progress.
- The right rail shows relations (blocks / blocked by / related), a mini outline
  for long bodies, and copy actions (id, slug, CLI command, link).

#### D. Docs

- **Docs index**: a Notion-like list, not a table. Group by ticket or "Project
  docs"; each row: title, snippet, tags, updated, author. Search. A prominent
  "New doc" action and a template menu (blank, bug writeup, decision note,
  runbook, spec). The editor writes the same markdown `body`.
- **Doc page**: a readable measure (~720px), serif title, small metadata line
  (ticket parent, tags, updated, author), body, and a right outline for long
  docs. Inline editing with a toolbar (bold, italic, code, link, heading, list,
  quote, code block) and `/` insertion that inserts markdown. Autosave with a
  visible saved state; keyboard `cmd+s` forces save, `esc` exits edit.
- **Ticket connection**: a doc shows its parent ticket; the ticket lists its
  docs. Deleting a ticket detaches docs — say so in the UI ("this doc will move
  to project docs").
- **Bug writeup**: when a doc has structured fields, render them as a
  symptom/errors/cause/fix/verification/source block above the body, with the
  raw error text in a copyable code block. Same for knowledge notes.
- Docs are editable by `editor`+; viewers see a clean read view with no
  affordances they cannot use.

#### E. Activity and logs

- **Project Activity** is the canonical log surface: one reverse-chronological
  feed merging logs, handoffs, resolutions, journal entries, new/edited docs, and
  decisions (accepted/proposed), grouped by day ("Today", "Yesterday",
  "12 Nov").
- Each row: kind icon + label, a title line (log = first line of body; doc =
  title; journal = title; decision = `ADR-0007 · title`), the target (ticket or
  plan link), actor, time, branch/PR/ref chips, and an expand affordance for the
  full markdown.
- Filters: kind, ticket, plan, tag, branch, date range, text (server FTS where
  available; body search for logs). Saved filter chips in the URL.
- Permalink for every entry. Logs keep `/logs/$log`; journal keeps
  `/journal/$entry`; docs get `/docs/$slug`.
- On a ticket, the same feed is scoped to that ticket and includes handoffs and
  resolutions first-class. Pin the newest handoff at the top as "Current
  handoff" with the resume command.
- A log is never shown as an untitled wall of text: derive a display title from
  its first line, keep the timestamp and target visible, and use the monospace
  branch chip.

#### F. Plans

- Index: grouped by parent (ticket/plan/none), each group collapsible; rows with
  status, progress bar (done/total), goal preview, tags, updated.
- Detail: goal as a document, steps as a nested list with statuses, progress
  roll-up, activity feed for the plan, and the ability to add a step (ticket)
  from the UI (the API supports `plan_id` on create).
- Status transitions are explicit; abandoned plans recede visually.

#### G. Decisions

- Register as a table (Linear-style) or a grouped list (by status), with
  proposed first. Keep the four summary tiles but make them filters, not
  dashboards.
- Detail: full-width page rather than a narrow sheet on desktop (the current
  sheet is fine on narrow screens). Show context, drivers, options with
  pros/cons, chosen outcome, why, consequences, links, version history, and the
  linked ticket/interview. Accept / reject / deprecate / supersede actions with
  the same confirmation rules the API enforces.
- A version diff is out of scope unless you propose it; at minimum show a
  timeline of versions with author and time.

#### H. Knowledge

- Global list with tag facets and search; rows show title, snippet, tags, date.
- Note page: title, tags, project label, structured bug block, body, copyable
  error blocks. Editable in place.
- Make the global nature obvious: "Available in every project" and no project
  switcher in the chrome.

#### I. Interviews

- Keep the three-column grilling room, but make it feel like a decision room:
  question nav with round grouping and status, a card with options and the
  recommendation, a discussion thread, and a staged-answer tray.
- Always show the ticket and the interview state ("agent working since 14:02",
  "waiting for you", "finished"), the settled count, and a clear exit back to the
  ticket.
- On finish, show what was proposed (ADRs created) with links.

#### J. Checks

- Desktop: list + run detail as today, but denser, with a clear outcome and the
  failing output expandable. Failed runs already appear in the Inbox. Runs carry
  no project relation, so keep them out of project activity and out of project
  lists unless the team adds a mapping.
- Web: a single informative empty state ("Checks run in the desktop app") with
  install guidance — never a fake list.

#### K. Create / edit surfaces

- A single **composer** pattern reused for ticket, plan, doc, journal entry and
  log: title, body (markdown), properties; save with `cmd+enter`. Decisions are
  not created by hand — an interview proposes them — so the decision surface is
  edit/revise/status only.
- Creation should be reachable from: sidebar `+`, section headers, command
  palette (`c` then type), ticket detail, and empty states.
- Respect permissions: viewers get read-only chrome; hide or disable writes with
  a tooltip, not a broken action.
- Show the slug that will be derived, and the CLI equivalent after creation.

#### L. Settings

- Project: name, description, archived, members and roles (owner/editor/viewer),
  share links (list, revoke), danger zone (delete with confirmation).
- Domain: roster (members, roles), name/description.
- This is the missing home for actions the API already supports.

---

## 7. The two hard problems, solved explicitly

### 7.1 Nested tickets

Ship all five affordances; each covers a different failure:

1. **Persistent tree state.** Expansion stored per project (URL + local store),
   survives navigation and reload. `Expand all` / `Collapse all` for the current
   filter. Loading children never collapses the rest of the tree.
2. **Ancestry everywhere.** On a ticket: a breadcrumb of ancestors with sibling
   arrows and a depth indicator. In lists: context rows when filtering, with
   muted ancestors. In search results: show `project › ancestor › … › ticket`.
3. **Subtree focus.** "Focus this subtree" hides the rest of the tree and leaves
   a breadcrumb to exit. This is the Linear "zoom" move and the fastest way to
   work inside a large map.
4. **Subtree roll-up.** Every parent row shows `done/total` and a thin progress
   bar, computed locally from loaded descendants (fall back to the server's
   `progress` for direct children). The ticket page shows a mini outline of the
   subtree in the right rail for jumping sideways.
5. **Map view for wayfinder.** For `wayfinder: map` tickets, a graph of
   dependencies plus the frontier groups (takeable / blocked / claimed /
   decided / out of scope). Keep the existing layout and geometry work — it is
   the right idea and only needs a home and better typography.

Do not flatten the tree into a table by default. Do not hide children behind a
modal. Do not make the user go back to the list to reach a sibling.

### 7.2 The state of the work

Define a reusable concept: **the digest**.

A digest is a reverse-chronological list of real events derived from records,
never a fabricated history:

- new log / handoff / resolution / journal entry / doc, with its creation time;
- a decision's `decidedAt` when it is accepted, and its creation time otherwise;
- child ticket opened/closed (derived from `createdAt`/`updatedAt` + status, and
  labelled as such — do not claim a transition time you do not have);
- the current state of a ticket (status, note, blockers, progress) shown as a
  *header*, not as an event.

Surface the digest in three places, same component, different scope:

- **Project Overview**: "Since your last visit" (local read marker) or "Recent
  activity".
- **Activity section**: full, filterable.
- **Ticket detail**: scoped to the ticket and its children.

Add a compact **Now strip** above the digest: In flight / Blocked / Waiting on
you / Last agent activity. Four numbers with names, not a chart.

The single most important string in the product is the ticket **note**. Make it
visible in: the ticket header, every ticket row (one line, truncated), the
in-flight panel, the digest header, and search results. If it is empty, show
"no status note" in a muted way and offer to add one.

---

## 8. Interaction model

### 8.1 Keyboard map (minimum)

| Keys | Action |
| --- | --- |
| `cmd/ctrl+K` | Command palette (search + navigate + create) |
| `?` | Shortcut sheet |
| `g` then `i` / `t` / `d` / `p` / `a` | Go to Inbox / Tickets / Docs / Plans / Activity |
| `j` / `k` | Next / previous row |
| `enter` | Open focused row |
| `esc` | Close overlay, else go up one level (detail → list, list → project) |
| `←` / `→` | Collapse / expand a tree row; with `alt`, previous/next sibling |
| `c` | Create (in context: ticket, doc, plan, log) |
| `s` | Status menu for the focused ticket |
| `e` | Mark read (Inbox) |
| `cmd+enter` | Submit composer / send interview answers |
| `cmd+\` | Toggle sidebar |
| `cmd+[` / `cmd+]` | Back / forward (desktop keeps native history) |

### 8.2 Command palette

- One input, three modes: search results (grouped by kind), navigation
  (projects, sections, docs), and actions (`New ticket`, `New doc`, `Go to
  inbox`, `Open checks`).
- Show recent items when empty, plus the number of unread inbox items.
- Filters: `#tag`, `@assignee`, `is:open`, `kind:doc` as a light query syntax
  that maps onto the API filters. Do not build a full query language.
- `cmd+enter` on a result opens it in a new pane/window where supported (desktop:
  new window is optional; web: new tab).
- Paste a folio URL to jump (already supported — keep it).

### 8.3 Feedback and motion

- Optimistic updates for status, note, assignee and read marks; reconcile on the
  live event.
- Live row updates: a brief highlight, never a layout jump. If new items arrive
  above the viewport, show a "N new" pill instead of moving content.
- Skeletons for list/detail loading; no blank screens. Keep the "Reconnecting…"
  status, and add a subtle offline state for the PWA.
- Toast for write confirmations; inline errors for validation; never a blocking
  modal for a recoverable error.

### 8.4 Empty, loading, error, gone

Every surface needs all four:

- **Empty**: explains what the thing is, offers a primary action, and shows the
  CLI command (keep this habit — it is one of the product's best ideas).
- **Loading**: skeleton matching the final layout.
- **Error**: message + retry, preserving the URL.
- **Gone/not found**: a calm page with a back link (the current `RecordGone` is
  a good model).

---

## 9. Visual system

### 9.1 Keep

- The warm paper palette, Hedvig Letters Sans/Serif, hairlines, square-ish
  corners, uppercase micro-labels (used sparingly), and the generative art as
  **brand moments** (login, workspace home empty state, share page footer) — not
  behind reading surfaces.
- Bloom components and Tailwind v4 tokens. Extend the theme; do not introduce a
  second design system or a component library.

### 9.2 Change

- **Density.** Introduce two densities: compact (13px base, 32–36px rows) for
  lists and boards, comfortable (15–16px body, 1.6 line height, 68–72ch measure)
  for docs and journal. Default: compact for tickets/activity, comfortable for
  docs. Persist the preference.
- **Type scale.** Establish 6 steps and use them consistently: display (serif,
  28–32), page title (20–24), section (13–14 medium), row title (13–14), meta
  (11–12), mono (11–12). Most UI text today sits between 12 and 16; only the
  serif display breaks out.
- **Color semantics.** Define one token per status and use it in icon + label +
  subtle background, never color alone: open (neutral), in progress (amber),
  blocked (red), pending (blue), done (keep the current indigo rather than
  introducing green), cancelled (muted). Keep destructive red distinct from
  blocked red by using the label and icon.
- **Elevation.** Borders, not shadows, for panels. Shadows only for overlays
  (palette, sheets, popovers).
- **Hierarchy.** One page title, one section treatment. Stop stacking eyebrow +
  section header + border + divider on every block. Use whitespace and a single
  hairline.
- **Reading surfaces.** Center the doc, cap the measure, add an outline, and let
  the body breathe. Lists can be full-width; documents cannot.

### 9.3 Status vocabulary (use these words)

`Open`, `In progress`, `Blocked`, `Pending`, `Done`, `Cancelled` for tickets;
`Draft`, `Active`, `Done`, `Abandoned` for plans; `Proposed`, `Accepted`,
`Rejected`, `Deprecated`, `Superseded` for decisions. Never invent synonyms
("Todo", "Doing", "Closed", "Archived" for status). Archive is a separate flag.

### 9.4 Accessibility

- WCAG AA contrast for text and status; do not encode state by hue alone.
- Full keyboard access; visible focus rings (currently a 2px ring — keep).
- `prefers-reduced-motion` and `prefers-contrast: more` are already supported;
  keep both working.
- 200% zoom must not break the three-pane layout — the layout should collapse to
  two panes and then one.
- Touch targets ≥ 40px on mobile; the row hover affordances must have a
  persistent equivalent.

---

## 10. Desktop vs web

One codebase, one design, platform-specific details.

| Concern | Desktop (Wails) | Web (PWA) |
| --- | --- | --- |
| Window chrome | Custom titlebar: draggable region, traffic-light inset, sidebar toggle. No browser chrome | Normal browser tab; page title reflects record |
| Navigation | Native history arrows in the titlebar/sidebar; `cmd+[`/`]` | Browser back/forward |
| Inbox badge | Dock badge with unread count | Favicon dot (optional) + in-app count |
| Read marks | Persisted in native KV store | `localStorage` fallback; no cross-device sync |
| Verify runs | Live list + run detail | Informational empty state only |
| Links | Open external links in the system browser | Normal |
| Offline | Not applicable | PWA shell; show an offline banner and cached last view |
| Window size | Min ~1000×700; support compact 1000–1200 | Responsive down to 360 |
| Menus | App menu with File/Edit/View/Go, shortcuts | None; palette and shortcut sheet carry discoverability |

Responsive plan:

- **≥1440px**: sidebar + list + detail + optional right rail (4 zones).
- **1024–1439**: sidebar + list/detail two-pane; right rail as an overlay.
- **768–1023**: collapsible icon sidebar; list and detail are separate pages
  with a back affordance.
- **<768**: bottom bar (Inbox, Tickets, Docs, Search, More) or a drawer; single
  column; tree depth rendered with a compact disclosure + depth chip rather than
  pure indentation; docs before dashboards.

---

## 11. Data and implementation constraints

### 11.1 API you can rely on

Base: `/api/folio`, PocketBase auth. Every project read carries `ref`.

| Need | Endpoint |
| --- | --- |
| Clients / domains | `GET /clients`, `PATCH /clients/{client}`, `POST /clients/{client}/domains`, `PATCH /clients/{client}/domains/{domain}`, `GET /domains` |
| Projects | `GET/POST /projects`, `GET/PATCH/DELETE /projects/{project}`; members `POST/PATCH/DELETE /projects/{project}/members[/{user}]` |
| Tickets | `GET/POST /projects/{project}/issues`, `GET/PATCH/DELETE /issues/{issue}`, `GET /projects/{project}/issues/{slug}`, `POST/DELETE /issues/{issue}/links[/{to}]`, `GET /issues/{issue}/frontier` (filters: kind, status, priority, assignee, tags, q, parent, plan, archived, limit, offset; sorting is client-side) |
| **Ticket brief** | `GET /issues/{issue}/brief` → `{ ticket, children, plans, journal, docs }` (children open-first; journal capped, `recent_journal`) |
| Ticket resume | `GET /issues/{issue}/resume` → handoff, logs, open children, closed count, plans, docs |
| Plans | `GET/POST /projects/{project}/plans`, `GET/PATCH/DELETE /plans/{plan}` (reads include `issues` and `progress`) |
| Entries (journal, doc, log, handoff, resolution) | `GET/POST /projects/{project}/entries`, `GET /projects/{project}/entries/{slug}`, `GET/PATCH/DELETE /entries/{entry}`, `POST /entries/{entry}/append`; filters `kind, q, branch, external_ref, issue_id, plan_id, tags, since, until` |
| Decisions | `GET /projects/{project}/decisions`, `/{number}`, `/{number}/versions`; `PATCH` content; `POST /status` and `POST /supersede`. There is no create route: interviews propose ADRs |
| Knowledge | `GET/POST /knowledge`, `GET/PATCH/DELETE /knowledge/{id-or-slug}` (filter project, unattached, tags, q) |
| Interviews | `GET/POST /issues/{issue}/interview`, `PATCH /issues/{issue}/interview`, `/pending`, `/sends`, `/finish`, `GET /issues/{issue}/interviews` |
| Search | `GET /projects/{project}/search`, `GET /search` (q, kind, tags, limit, offset; FTS5, title weighted) |
| Shares | `GET /projects/{project}/shares`, `POST /issues/{issue}/shares`, `POST /plans/{plan}/shares`, `DELETE /shares/{share}`, public `GET /api/share/{token}` |
| Feedback | `GET /projects/{project}/feedback`, `GET /projects/{project}/sites`, plus `/feedback/threads/...` and `/feedback/docs/...` actions |
| Sites | `GET/POST /projects/{project}/sites`, `DELETE /projects/{project}/sites/{host}` |

The REST surface uses **`issues` and `entries` as the path segments**, not
`tickets` and `journal`. Note that `apps/docs/folio-api.md` still documents
`/tickets`, `/journal` and `/docs`; treat the handler
(`packages/folio-core/adapters/httpapi/handler.go`) and the CLI client
(`apps/cli/internal/client/`) as the source of truth. There is no `/docs`
collection: a doc is an entry with `kind=doc`.

Limits: `MaxPageSize = 500`, default 50. A project can exceed one page, so a
tree view needs either a deliberate "load more" per level or a note that counts
are per page. Realtime: PocketBase subscriptions per collection; a write from the
CLI appears live.

### 11.2 What the redesign must not assume

- No per-status event history (see 2.11).
- No agent identity in authorship.
- No block IDs, comments, backlinks or doc hierarchy.
- No notifications, watchers or mentions.
- No server-side saved views or read markers.
- No new REST endpoints unless the user approves a backend change. If a design
  idea needs one, list it explicitly under "Backend proposals" with the smallest
  possible shape (for example: `ActivityEvent { kind, at, actor, target }`, a
  `parent_doc_id`, or a `source: agent|human` field).

### 11.3 Implementation rules

- Work inside `packages/folio-ui`; both apps consume it. Add routes with
  TanStack Router file routes and regenerate `routeTree.gen.ts`.
- Use Bloom primitives; extend `packages/folio-ui/src/styles/tailwind.css`
  `@theme` tokens rather than hardcoding colors.
- Keep filter state in the URL with nuqs, following `routing/list-filters.ts`.
- Keep the existing hooks and container/ports; add hooks where missing (docs,
  journal, logs create/edit, plan create, member management).
- Every new write path must respect roles (`owner`/`editor` can write; `viewer`
  read-only).
- Markdown is the storage format: build a markdown editor with a live preview
  and a formatting toolbar; do not build a block database.
- Tests: add component/page tests for new surfaces (Vitest + Testing Library),
  and keep the existing suite green. Respect `oxlint`/`oxfmt`.
- Do not add a UI library, an editor framework, or a state manager without
  asking. `bloom`, `lucide-react`, `motion`, `nuqs` and `zustand` are already
  available.

---

## 12. Deliverables

Produce, in this order. Do not start implementation before step 3 is approved.

1. **IA map** — a one-page diagram of the shell, sidebar, routes and screen
   inventory, with the old→new route mapping (redirects included).
2. **Flows** — five flows as simple step diagrams:
   - find a nested ticket and go back up;
   - review what an agent did since yesterday;
   - read/edit a doc;
   - answer an interview and land on the resulting ticket;
   - create a ticket and see it in the tree without losing place.
3. **Wireframes** — low-fidelity, for: shell, inbox, project overview, tickets
   list (list + board + map), ticket detail with activity, docs index, doc page,
   activity feed, plans, decisions, knowledge, empty/loading/error states, and
   mobile.
4. **Visual design** — high-fidelity for the same surfaces at 1440 desktop and
   390 mobile, light and dark, plus a token sheet (CSS variables compatible with
   Tailwind v4 `@theme`) and the component inventory mapped to Bloom primitives
   with named gaps.
5. **Interaction spec** — keyboard map, palette behaviour, live-update
   behaviour, optimistic writes, focus management, empty/loading/error copy.
6. **Implementation plan** — ordered slices, each shippable: shell + sidebar;
   tickets workspace; ticket detail + activity; docs; activity feed; overview;
   inbox; settings; responsive pass. Include the files to touch and the tests to
   add per slice.
7. **A runnable prototype** of the shell + tickets workspace + ticket detail,
   using real data where possible and fixture data where not. If you implement
   in the repo, run `pnpm --filter @thom/folio-ui typecheck` and the UI tests.

Format: markdown for specs, images or a linked prototype for visuals. Put
everything under `docs/ui/` and reference the exact screens.

---

## 13. Definition of done

The redesign is done when a developer can, without using the CLI and without
asking where something lives:

- [ ] Open the app and see, in one screen, what needs them and what changed
      across their projects.
- [ ] Reach any project in one click from anywhere, and any section in two.
- [ ] See the full tree shape of a project's tickets, expand/collapse it, and
      keep that state across navigation.
- [ ] Open a ticket four levels deep, see its ancestors and siblings, and return
      to any of them in one action.
- [ ] Read a ticket's whole story — body, note, logs, handoff, resolution,
      children, plans, docs, decisions — on one page.
- [ ] Find and read a doc in two clicks, then edit it and see the change
      persisted.
- [ ] Scan a project's activity by day, filter it by ticket or kind, and jump to
      the record.
- [ ] Answer an interview and land on the ticket with the proposed ADRs visible.
- [ ] Triage the Inbox to zero and see the dock badge follow (desktop).
- [ ] Do all of the above with the keyboard only.
- [ ] Use it at 1440 desktop, 1024 laptop and 390 phone without losing the
      primary action.
- [ ] See honest empty/loading/error states, including the web's lack of verify
      runs.
- [ ] Never see a fabricated event, a fake agent avatar, a dead link, or a
      write affordance the role cannot use.

---

## 14. Open decisions to confirm with the user

Ask before building, and record the answers in the spec:

1. **Editor depth.** Markdown editor with formatting toolbar and `/` insertion
   (fits the current storage) versus a block editor (needs a new document model
   and probably a backend change). Recommendation: markdown editor.
2. **Backend changes.** Is an additive activity/event table allowed? It would
   unlock real status history and a trustworthy timeline. If not, derive
   everything from `createdAt`/`updatedAt` and label it as derived.
3. **Journal vs Activity.** Keep "Journal" as a separate feed, or fold journal
   entries into Activity and keep only Docs as the writing surface?
   Recommendation: keep Journal as a feed, make Activity the merged view, and
   remove the mixing of docs into Journal.
4. **Brand tone.** Keep the serif and generative art (editorial, distinctive) or
   move to a neutral, dense productivity look? Recommendation: keep the serif
   for docs/titles and the art for brand moments; densify the rest.
5. **Docs scope.** Is a doc only ever project-level or ticket-level (current
   model), or do you want doc nesting/backlinks (backend change)?
6. **Mobile scope.** Is the phone a read-first companion or a full workspace?
   Recommendation: read, triage, answer interviews; full editing stays desktop.

---

## Appendix A — vocabulary and copy

- Say **ticket**, not issue (the API says `issues`; the product says tickets).
- Say **doc**, **journal**, **log**, **handoff**, **resolution**, **decision**
  (`ADR-0007`), **interview**, **check**.
- Never say "task" for a ticket or "comment" for a log.
- Keep the CLI strings exact: `folio ticket create`, `folio worklog write`,
  `folio stop`, `folio resume`, `folio interview`, `folio-verify`.
- Relative time in feeds ("2h ago"), absolute time in detail (`14:02 · 12 Nov
  2026`), date-only in lists.
- Empty states: what it is, why it is empty, one action, the CLI equivalent.
- Errors: what failed, what to do next, retry.

## Appendix B — seed data to design against

`cd apps/base && go run . seed` creates `user@test.com` / `pass@test` and two
projects mid-flight: a ticket each, plans with real progress, tickets in several
states, logs with actual decisions, and nested work. Design against this, not
against lorem ipsum. Add fixtures for: a 4-level tree, a map with a frontier, a
ticket with three docs and a handoff, an interview with a pending round, a doc
with structured bug fields, and a project with 60+ tickets (to prove density and
pagination).

## Appendix C — file map for verification

| Area | Path |
| --- | --- |
| Shared UI routes | `packages/folio-ui/src/routes/` |
| Screens | `packages/folio-ui/src/pages/` |
| Shell / chrome | `packages/folio-ui/src/components/app-shell.tsx`, `components/breadcrumbs.tsx` |
| Domain types | `packages/folio-domain/src/core/domain/` |
| Data hooks | `packages/folio-ui/src/app/` |
| Filters / URL state | `packages/folio-ui/src/routing/list-filters.ts` |
| Tokens | `packages/folio-ui/src/styles/tailwind.css` |
| Desktop bridge | `apps/desktop/frontend/src/` |
| API docs | `apps/docs/folio-api.md` (stale on the `issues`/`entries` paths — trust the handler) |
| CLI guide (the agent's mental model) | `apps/cli/guide/` |
| Backend rules | `packages/folio-core/README.md`, `packages/folio-core/services/` |
