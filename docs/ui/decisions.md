# Open decisions, answered

Answers to section 14 of `redesign-brief.md`. Every other spec in `docs/ui/` follows these.

| # | Decision | Answer | Consequence |
| --- | --- | --- | --- |
| 1 | Editor depth | Markdown editor with a formatting toolbar and `/` insertion | Bodies stay markdown strings. No block model, no backend change |
| 2 | Backend changes | None | The digest is derived from `createdAt`/`updatedAt` and labelled as derived. No status history, no agent/human split, no doc nesting |
| 3 | Journal vs Activity | Keep Journal as its own feed; Activity is the merged view | Docs leave the Journal list and get their own section |
| 4 | Brand tone | Bloom strict, art kept | One sans face plus mono. Sentence-case labels, no uppercase micro-labels, no serif display. Generative art only on login, the empty workspace home and the share page footer |
| 5 | Docs scope | Project-level or ticket-level only | Follows from 2. The docs index groups by ticket, with no tree |
| 6 | Mobile scope | Read and triage, later parked | Superseded on 3 Dec 2026 by decision 7 |
| 7 | Platform | Desktop app only (Wails, macOS) | Custom titlebar with traffic lights and native history. Phone screens and the public share page moved to `Parked: web and phone`. No PWA offline mode and no web-only Checks state. The "Reconnecting…" banner stays: the realtime socket can drop on desktop too |

Decision 1 was not asked. A block editor would contradict the brief's own rule against a second document model, so the recommendation was taken.

## Where the brief and Bloom disagree, and what wins

| Brief says | Bloom says | Wireframes follow |
| --- | --- | --- |
| Hedvig Letters Serif for display and page titles | One face, `font-bloom-display`, plus `font-mono` | Bloom |
| Uppercase, letter-spaced micro-labels | Titles sentence case, never uppercase | Bloom |
| Warm-tinted card `hsl(45 18% 96%)` | `surface` equals `canvas`; blocks are separated by a 1px line | Bloom |
| Status uses icon + label + subtle background | Status labels use `labelTones`: a 10% wash, text stays foreground in light | Both agree |
| Three-pane desktop layout | `Page.Content` caps content at `max-w-sm` | Brief. The app is desktop-only, so `Sidebar.Layout` with panes; `max-w-sm` does not apply |
