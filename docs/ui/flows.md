# Flows

Deliverable 2. Ticket names come from the seed's `folio` project.

## 1. Find a nested ticket and go back up

```
Sidebar › folio › Tickets  (or g t)
  → tree opens with the expansion state saved for this project
  → ▾ Make the work legible › ▾ Plan the graph view   (→ expands, state persists)
  → j/k to "How dense does the graph get", enter
  → detail pane: ancestry strip "Make the work legible › Plan the graph view · depth 3"
  → alt+↓ next sibling "Prototype the rail"   (or rail: Siblings list)
  → click "Make the work legible" in the strip, or esc twice
  → back on the parent; the tree kept its expansion
```

## 2. Review what an agent did since yesterday

```
Sidebar › folio › Overview
  → Now strip: In flight, Blocked, Waiting on you, Last agent activity
  → "Since your last visit" digest, grouped by day, from the local read marker
  → click a log row: expands in place; "Open permalink" goes to /logs/$log
  → need more: Activity (g a), filter Kind = Logs, Ticket = How dense does the graph get
  → the read marker moves when the digest scrolls past its last unread row
```

## 3. Read and edit a doc

```
Sidebar › folio › Docs  (g d)
  → "Architecture" in Project docs
  → doc page, read view, outline on the right
  → e (or Edit): toolbar appears, body becomes editable markdown
  → type "/co" → slash menu → Code block inserts ```
  → autosave shows "Saved"; cmd+s forces it; esc leaves edit mode
  → viewers never see Edit or the toolbar
```

## 4. Answer an interview and land on the ticket

```
Inbox (g i) › Interview row › enter
  → /interview/$ticket: question nav | question card | thread
  → pick an option or write an answer; it stages in the tray
  → cmd+enter sends; the header shows "agent working since ‹time›"
  → when the agent finishes: proposed ADRs listed with links
  → "Back to ticket": ticket detail, Decisions tab shows the proposed ADRs
```

## 5. Create a ticket without losing place

```
Tickets tree, focus on "Plan the graph view"
  → c: composer sheet; Parent is prefilled with the focused ticket
  → title, body, priority, size, tags; derived slug shown under the title
  → cmd+enter: the row appears under its parent, live, with a brief highlight
  → focus stays where it was; nothing above the viewport moves (a "1 new" pill instead)
  → toast shows the CLI equivalent: folio ticket create "…" --parent <id>
```
