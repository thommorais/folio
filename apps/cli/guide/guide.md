# folio CLI

`folio` is a Go/cobra CLI over the folio HTTP API. `folio <command> --help`
gives the current flags; this guide covers what help does not say.

Record kinds under a project:

- **tickets**: units of work, sluggable.
- **plans**: intent, with tickets as steps.
- **journal**: what happened, newest first. Yours, per project, and optional.
- **docs**: reference, sluggable.
- **ADRs**: one decision each, numbered `ADR-0007`.
- **work logs**: hang off one ticket or plan and carry what a later session needs to resume it.

Topics with their own reference:

- Running a grilling ticket as an interview: run `folio skills get --reference interviews`.
- Running wayfinder against folio: run `folio skills get --reference wayfinding`.
- Reading, revising, accepting, superseding or exporting an ADR: run `folio skills get --reference adrs`.
- Debugging an error, or saving a fix, snippet or tool quirk with `folio kb`: run `folio skills get --reference knowledge`.

## Select a project first

Tickets, plans, journal, docs, ADRs, tags and search need a project. Without one
they fail with an error that names the three ways to give one. Commands given a
global id need none: `worklog`, `interview`, `kb`, and `ticket get`,
`ticket brief`, `doc get`, `resume` and `stop`.

```bash
folio use acme/web/folio --here      # binds this directory and everything below it
eval "$(folio use acme/web/folio)"   # exports FOLIO_PROJECT for this shell
folio use                            # prints the current selection to stderr
eval "$(folio use --clear)"          # unsets the export; --clear --here drops the binding
```

- Precedence: `-p/--project`, then `FOLIO_PROJECT`, then the directory binding.
- Each fresh shell loses the export, so an agent binds with `--here`.
- `folio use <project>` checks the ref against the API, so a typo fails there
  and not on the next command.
- A project is `client/domain/slug` or its id. `folio project list` prints the
  ref first. A bare slug is refused, because a slug is unique only within its
  domain. A binding stored as a bare slug stops working: rerun `folio use` with
  the full ref.
- A record slug (`ticket get`, `doc get`, `ticket brief`, `resume`, `stop`,
  interviews) resolves only with a project selected, because it is unique only
  within a project. With a project selected, the argument is tried as a slug
  first, then as an id.

## Authentication

`folio login` caches a token. Precedence for url and token: flag, then
`FOLIO_URL` / `FOLIO_TOKEN`, then the cached login. A token works only for the
host that issued it, so a URL from a flag or the environment uses the cached
token only when it names the cached host. Default URL: `https://folio.journ.app`.
`--url` takes a bare host: loopback gets `http`, any other host `https`.

## Input and output

- To read output yourself, use the default table: it costs fewer tokens. Use
  `--json` (on every command) when a program parses the output.
- Bare `folio` opens the TUI on a terminal and prints help in a pipe or CI.
- A `-` reads stdin: `--body -` on create, add and update commands, `worklog write -`,
  `ticket resolve --detail -`, `interview finish --doc -`, `stop <ticket> -`.
  `journal append --section -` adds to an entry without rewriting it.
- `create` takes the title as a positional argument. `update` is a patch: unset
  flags stay as they are, and an update with no field is an error.
- A write prints the record's id on its first line, then only what the server
  decided: `slug:` from a create, `blocked` when a dependency is open, `status:`
  from `ticket resolve`. Take the first line to chain the id.
- When one step clearly follows, the last line is `next: <command>`: the
  frontier of a new map, the interview of a new grilling ticket, the parent to
  close once its last child closes, a step for a new plan, a handoff after
  `resume` and `resume` after a handoff. `--json` prints the record alone.
- List commands take `--limit` and filters (`<cmd> list --help`). `--status`
  and `--tags` are comma separated. Journal, work log, doc and kb lists are
  newest first, so `--limit N` gives the newest N.
- Deletes have no prompt. `ticket delete` detaches its plans, journal, docs and
  work logs. `plan delete` detaches its tickets and work logs. `project delete`
  destroys everything under the project and needs `--yes`.

```bash
folio ticket create "Mobile nav" --body "No nav below md." --tags frontend,bug
folio ticket create "Add the hamburger" --parent <id> --tags frontend,bug
folio ticket update <id> --status done
folio journal write "Shipped mobile nav" --branch develop --pr 42 --ticket <id> --tags frontend,release
```

## Tickets

A ticket is the one unit of work, however small.

- Statuses: `open,in_progress,blocked,pending,done,cancelled`. Plans have their
  own: `draft,active,done,abandoned`.
- `--parent <id>` puts a ticket under another. `--plan <id>` makes it a step of
  a plan. `ticket list --parent` and `--plan` list them. `--due` takes an RFC
  3339 date.
- `--note "<one line>"` records where the work stands now: one line, at most
  200 characters. The server stamps the time. Read the note before you work on
  a ticket, and set it when the state changes. `--note ""` clears it. Closing a
  ticket keeps the note.
- `--size` takes 1, 2, 3, 5 or 8. With priority it ranks value per unit of
  effort, so a small high-priority ticket comes first. A ticket without a size
  scores zero and sorts last.
- `--depends-on <ids>` records blockers and replaces the whole set. "blocked" on
  a read is derived from open blockers and never stored. The `blocked` status is
  separate and set by hand. Loops in parents or dependencies are refused.
- `--wayfinder` is `map`, `research`, `prototype`, `grilling` or `task`, a field
  and not a tag. No wayfinder means **work**, `map` is a map, the other four are
  **decisions**. A decision closes only with an answer, through `ticket resolve`.
  The first answer is kept: resolving again with the same answer changes
  nothing, and a different one exits 4 until the ticket is reopened.
- Closing a ticket (done or cancelled) is refused while a live direct child is
  open. Archived children do not count. The refusal says how many are left.
- `--archive` and `--unarchive` exclude each other. An archived ticket keeps its
  status, drops out of every list, `ticket brief`, `ticket frontier` and search
  (`ticket list --archived` shows only those), and `ticket get` still finds it.
  An archived blocker stops blocking until it is restored. Archiving leaves the
  children as they are.

## Tags are a closed vocabulary

A write refuses a tag outside the list and suggests a spelling. A record usually
carries one tag from each axis:

- **context**: api, backend, cli, db, design, docs, frontend, infra, mcp, mobile, tui, web
- **kind**: bug, chore, decision, deploy, dx, perf, refactor, release, security, spike, test

`folio tags` tallies use, and `--unused` adds the tags nothing carries. A `*` in
that table marks a tag outside the vocabulary, older than the list or written
through the API. `--tags` on a write replaces the whole set, so read the current
tags before you add one. Tag every ticket you create: an untagged ticket is
findable only by title.

## Sessions on a ticket

Open every session on a known ticket with `folio resume <ticket>`. It prints the
latest handoff, work logs since, the map's next steps, open children, live
plans, doc pointers, then the body. A `drift:` line means the checkout differs
from the handoff: check out the handed-off branch, or tell the user why not,
before you work.

End a session with `folio stop <ticket> --outcome <outcome> -` only when the
ticket stays open with work for another session. A finished ticket gets
`--status done` and no handoff, and closing several tickets in a row needs no
handoffs. Setting done or cancelled retires the handoff (`resume` and
`folio handoffs` skip it, `--all` lists it), and reopening brings it back.

`--outcome` is required. `failed` means the session could not finish its step,
and `resume` shows it to the next session. Finished work with bad results is
`succeeded`.

`stop` exits 4 on uncommitted changes and lists them. It never commits: get the
commit approved as the user's rules require, commit, rerun. `--allow-dirty`
records the paths when the user chose to leave work uncommitted. The handoff is
the next session's whole briefing, so stop before context runs out:

```bash
folio stop <ticket> --outcome succeeded - <<'EOF'
State: coverage widget renders; no entitlement lock.
Next: hasFeature gate on product rows (c1).
Trap: subscribedCountries empty in dev seed.
EOF
```

## Reading

- `folio ticket brief <ticket>` gives a ticket with its children, plans, journal
  and docs in one call, closed children included. Open children come first and
  each row names its kind. Journal is the 10 most recent (`--recent-journal`).
  On a map the open decisions come first; `folio ticket frontier <map>` lists
  only the takeable ones.
- `folio search` covers tickets, plans, docs, journal, work logs, resolutions
  (`--kind decision`), ADRs (`--kind adr`, listed as `ADR-0007`) and knowledge,
  each hit with a snippet. With a term, hits rank by relevance; with only
  `--tags`, newest first. `--all` searches every project you can read. Use it
  when you do not know where a record lives, and `ticket brief` when you do.

```bash
folio search "index strategy" --kind journal,doc --limit 5 --json
folio search --tags decision
```

## Work logs

```bash
folio worklog write "Mapbox rejects feature-state in a filter" --ticket <id>
folio worklog write - --plan <id> <<'EOF'
Longer note from stdin.
EOF
folio worklog list --ticket <id>
```

`list` and `write` take exactly one of `--ticket` or `--plan`. `delete` takes the
entry id only.

## Writing bodies

Every body (handoff, work log, resolution, journal, doc, kb note, ticket body,
`--detail`, `--section`) is read by a later agent and shown to people in the web
app. Write it terse, one fact per line, in markdown: `##` headings for sections,
`-` lists for facts and steps, backticks for a command, path, flag or
identifier, a fenced block with its language for longer code or output, and
`[text](url)` for links. A one-line work log needs only backticks.

Use ids or slugs with the CLI and titles with people:

- Prefer the id you hold. Use the slug when the user gave it, or in a command
  you hand the user, since they can read and type it.
- Call a record by its title in your replies and in bodies. Put an id or slug in
  a body only where a later agent must pass it to a command.
- Holding only an id, run `ticket get` or `ticket brief` to learn the title
  before you mention the record.
