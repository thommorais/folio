# folio local backend

A local-first folio backend that stores projects, tickets, plans, entries and
knowledge as Markdown files. The CLI is the only interface in this crate set.
Every data command accepts `--json` for agents and scripts, and `folio skills` prints
the agent guide.

## Architecture

The code is split into seven crates with dependencies pointing inward.

| Crate | Responsibility | Depends on |
| --- | --- | --- |
| `folio-domain` | Entities, value objects, validation and domain errors | `chrono`, `slug`, `thiserror` |
| `folio-application` | Ports and use cases | `folio-domain` |
| `folio-adapter-markdown` | Markdown, filesystem and workspace lock implementation of the ports | `folio-domain`, `folio-application` |
| `folio-adapter-git` | Git status, pull, commit and push implementation of the sync port | `folio-domain`, `folio-application` |
| `folio-adapter-pocketbase` | Read-only importer for the old PocketBase SQLite database | `folio-domain` |
| `folio-adapter-claude` | Claude Code transcript discovery, parsing and tailing | `folio-domain` |
| `folio-cli` | Composition root and terminal interface | all |

The domain has no filesystem, serialization, CLI or adapter dependency. The
application has no filesystem dependency and talks only to port traits. The
Markdown adapter is the only crate that reads or writes files. A future BaaS,
iCloud or database adapter implements the same ports without changing the
domain or the use cases.

## Workspace layout

```
folio.toml
projects/<project>/project.md
projects/<project>/tickets/<slug>.md
projects/<project>/tickets/<ticket-id>/events.ndjson
projects/<project>/plans/<slug>.md
projects/<project>/decisions/ADR-0007.md
projects/<project>/interviews/<slug>.md
projects/<project>/interviews/<id>/events/<seq>.md
projects/<project>/feedback/<id>.md
projects/<project>/sessions/<source-id>.md
projects/<project>/sessions/<source-id>/events.ndjson
projects/<project>/sessions/<source-id>/blobs/<sha256>
projects/<project>/entries/docs/<slug>.md
projects/<project>/entries/journal/<slug>.md
projects/<project>/entries/logs/<id>.md
projects/<project>/entries/handoffs/<id>.md
projects/<project>/entries/resolutions/<id>.md
knowledge/<slug>.md
```

Each file has YAML frontmatter and a Markdown body. The `schema` field is the
file format version. IDs are ULIDs kept in frontmatter; slugs are derived from
titles and made unique within their scope.

## Commands

```
folio init [--name NAME] [--path PATH] [--agent claude|codex|both] [--hooks]
folio status
folio stats
folio doctor

folio project create NAME [--description TEXT]
folio project list
folio project show PROJECT
folio project rename PROJECT NAME

folio worklog write BODY|- [--ticket TICKET|--plan PLAN] [--project PROJECT]

folio review import --project PROJECT --ticket TICKET [--review ID] [--all]

folio note BODY|- --project PROJECT [--ticket TICKET] [--plan PLAN]
                  [--kind auto|log|journal|doc|handoff|resolution]
                  [--title TITLE] [--tags a,b] [--outcome succeeded|failed]

folio ticket create TITLE --project PROJECT [--body TEXT] [--priority low|medium|high]
                     [--size 1|2|3|5|8] [--parent TICKET] [--plan PLAN]
                     [--tags a,b] [--note TEXT]
folio ticket list --project PROJECT [--status open,in_progress] [--parent TICKET]
                   [--plan PLAN] [--tags a,b] [--query TEXT] [--all]
folio ticket show PROJECT TICKET
folio ticket update PROJECT TICKET [--title TEXT] [--body TEXT] [--status STATUS]
                     [--priority PRIORITY] [--size N] [--note TEXT] [--tags a,b]
                     [--parent TICKET|--clear-parent] [--plan PLAN|--clear-plan]
                     [--expect-updated-at RFC3339] [--archive|--unarchive]
folio ticket resolve PROJECT TICKET ANSWER [--detail TEXT|-]
folio ticket children PROJECT TICKET [--all]
folio ticket history PROJECT TICKET

folio claim TICKET --project PROJECT [--ttl-minutes 30] [--session ID] [--force]
folio release TICKET --project PROJECT
folio claims --project PROJECT

folio plan create TITLE --project PROJECT [--goal TEXT] [--ticket TICKET]
                   [--status draft|active|done|abandoned] [--tags a,b]
folio plan list --project PROJECT
folio plan show PROJECT PLAN

folio doc create TITLE --project PROJECT [--body TEXT|-] [--ticket TICKET]
                 [--slug SLUG] [--tags a,b]
folio doc list --project PROJECT [--ticket TICKET] [--query TEXT]
folio doc show PROJECT ENTRY
folio doc append PROJECT ENTRY SECTION

folio journal create TITLE --project PROJECT [--body TEXT|-] [--ticket TICKET]
                      [--slug SLUG] [--tags a,b]
folio journal list --project PROJECT [--ticket TICKET] [--query TEXT]
folio journal show PROJECT ENTRY

folio log write BODY|- --project PROJECT (--ticket TICKET|--plan PLAN) [--tags a,b]
folio log list --project PROJECT [--ticket TICKET] [--plan PLAN] [--query TEXT]

folio handoff write BODY|- --project PROJECT --ticket TICKET
                  --outcome succeeded|failed [--tags a,b]
folio handoff list --project PROJECT --ticket TICKET

folio resume PROJECT TICKET [--compact]
folio search QUERY [--project PROJECT]

folio knowledge create TITLE [--body TEXT|-] [--tags a,b]
folio knowledge list
folio knowledge show NOTE

folio decision propose TITLE --project PROJECT [--context TEXT]
                      [--driver TEXT] [--option KEY=TEXT] [--chosen KEY]
                      [--why TEXT] [--positive TEXT] [--negative TEXT]
                      [--link URL] [--issue TICKET] [--interview INTERVIEW]
                      [--question ID] [--created-by WHO] [--slug SLUG]
folio decision from-interview PROJECT INTERVIEW QUESTION [--created-by WHO]
folio decision revise PROJECT NUMBER TITLE [--context TEXT] [--driver TEXT]
                      [--option KEY=TEXT] [--chosen KEY] [--why TEXT]
                      [--positive TEXT] [--negative TEXT] [--link URL]
folio decision list --project PROJECT [--status proposed|accepted|rejected|deprecated|superseded]
folio decision show PROJECT NUMBER
folio decision accept PROJECT NUMBER
folio decision reject PROJECT NUMBER
folio decision deprecate PROJECT NUMBER
folio decision supersede PROJECT NUMBER --by NUMBER

folio interview create TOPIC --project PROJECT [--issue TICKET] [--created-by WHO]
folio interview list --project PROJECT [--status active|completed|abandoned]
folio interview show PROJECT INTERVIEW
folio interview add-question PROJECT INTERVIEW TITLE [--body TEXT]
                         [--option KEY=TEXT] [--dep QUESTION] [--round N]
folio interview answer PROJECT INTERVIEW QUESTION (--option KEY|--text TEXT)
folio interview skip PROJECT INTERVIEW QUESTION
folio interview complete PROJECT INTERVIEW
folio interview history PROJECT INTERVIEW
folio interview term PROJECT INTERVIEW TERM DEFINITION [--avoid SYNONYM]
folio interview recommend PROJECT INTERVIEW QUESTION --option KEY [--why TEXT]
folio interview message PROJECT INTERVIEW QUESTION TEXT [--role agent|user]

folio feedback create PROJECT [CONTENT] --page PATH [--host HOST] [--kind doc|thread]
                        [--xpath XPATH] [--x X] [--y Y] [--issue TICKET]
                        [--author WHO]
folio feedback list --project PROJECT [--status open|resolved|dismissed]
folio feedback show PROJECT FEEDBACK
folio feedback message PROJECT FEEDBACK TEXT [--author WHO]
folio feedback correction PROJECT FEEDBACK TEXT [--author WHO]
folio feedback resolve PROJECT FEEDBACK
folio feedback dismiss PROJECT FEEDBACK
folio feedback correction-resolve PROJECT FEEDBACK CORRECTION

folio sync status
folio sync init
folio sync pull
folio sync commit -m MESSAGE
folio sync push

folio skills

folio migrate pocketbase --db PATH [--dry-run] [--force]
```

`--root` selects the workspace and defaults to walking up from the current
directory to the nearest `folio.toml`. `-` reads a body from stdin. Search
covers tickets, plans, entries, decisions, interviews and knowledge.
`session` takes a source session id or a folio session id.

## JSON output

Add `--json` to any command. Lists return arrays; single records return objects;
errors go to stderr as `{"error": "..."}`. Examples:

```
folio ticket show acme-web oauth-callback --json
folio ticket list --project acme-web --json
folio resume acme-web oauth-callback --json
folio search replay --project acme-web --json
folio search replay --project acme-web --kind decision --json
folio sync status --json
```

The agent guide is in `crates/folio-cli/AGENT.md` and is printed by
`folio skills` (`folio guide` is an alias).

## Migration

`folio migrate pocketbase --db PATH` imports the old PocketBase database into
the Markdown workspace. It preserves projects, tickets, plans, entries,
decisions, interviews, interview events, feedback, links, tags, client/domain
grouping, authored-by emails and knowledge writeups.

- The target workspace must exist (`folio init`).
- A non-empty workspace requires `--force`.
- `--dry-run` reads and reports without writing.
- Handoffs with no `outcome` in their legacy metadata are recorded as
  `succeeded` and counted in the report.
- Share links are deliberately out of scope and counted as
  `shares_out_of_scope`; there is no local equivalent for published read-only
  pages. Feedback page anchors, widget IDs, messages and corrections are
  preserved. Old decision versions are folded into the current decision;
  version history remains in Git.

Decisions keep their old IDs and numbers, so `supersedes` and `superseded_by`
survive without remapping. Projects keep their old IDs, so parent, plan,
dependency and resolution links survive without remapping. Project slugs that collided across the old
client/domain hierarchy are suffixed with the domain slug.

## Review compatibility

`folio review import` reads the JSON array from `folio-review findings REVIEW
--format json` on stdin and creates one child ticket per open/confirmed finding.
Fixed, dismissed and obsolete findings are skipped unless `--all`. Existing
children with the same title are not duplicated. The body carries review id,
finding id, severity, category, location, author and stances; tags mark the
review and finding.

## Verify compatibility

`folio worklog write` is the compatibility path used by `folio-verify --ticket`
and `--plan`: it writes a log and prints only the new entry id on stdout. The
project can be inferred when exactly one project contains the ticket or plan.
The verify JSON report is not parsed; the report Markdown is stored as the log
body.

## Ticket history

Ticket mutations append to `tickets/<ticket-id>/events.ndjson`: create, note,
status, update, resolve, archive and unarchive. `folio ticket history` prints the
timeline; `--json` returns it. No pre-history is invented for migrated tickets.

## Claims

`folio claim` stores an advisory lease in `.folio/claims.json`; it is local and
ignored by Git. A second live claim is refused unless `--force`. `folio claims`
lists live claims and `folio release` removes one. Claim and release are also
recorded in ticket history. Cross-machine claims are advisory; Git is not a
lease service.

## Capture

`folio capture import` reads Claude Code JSONL from `~/.claude/projects` by
default, or a given file/directory. It writes:

- `projects/<project>/sessions/<source-session-id>.md` — session metadata;
- `projects/<project>/sessions/<source-session-id>/events.ndjson` — normalized
  events;
- `.folio/capture/raw/<source-session-id>.jsonl.gz` — local-only raw archive.

The parser keeps messages, tool calls, tool results, file changes, system
messages and optional thinking. Internal Claude line types, `isMeta` lines and
duplicate `tool_result` blocks are skipped. Tool output is bounded; secret paths
are redacted. `capture watch` polls and re-imports changed transcripts.

A session resolves its project explicitly (`--project`) or from the only
project in the workspace. Its ticket is resolved from `FOLIO_TICKET`, a branch
slug such as `feat/<ticket>` or the single in-progress ticket. `session attach`
sets it later.

`capture status` reports session, event and raw-archive counts. All capture and
session commands support `--json`.

`session summarize` writes a deterministic log or handoff from the session and
updates the same entry on a second run. `session snapshot` records the current
Git HEAD/status as a snapshot event. `capture watch` takes a Git snapshot after
importing a changed session, tied to the last `turn.end` and skipped when that
turn already has one. Snapshots are preserved across re-imports. `session blob`
prints a stored blob by hash.

`capture hook` reads a Claude hook payload on stdin. `session-start` prints
compact ticket context; `pre-compact` and `stop` import the transcript and take
a snapshot, and `stop` marks the session ended. It is silent on failure and
disabled with `FOLIO_CAPTURE=0`. `folio init --agent claude --hooks` merges
`SessionStart`, `Stop` and `PreCompact` hooks into `.claude/settings.json`;
existing settings and unrelated hooks are preserved.

`capture prune` removes local raw archives older than the cutoff; it does not
delete sessions or Git-tracked events. `stats` summarizes the workspace and
`doctor` checks workspace, Git, agent blocks and capture health.

Blobs are not implemented yet; file content is capped inline. Sharing, a web
reader and realtime are out of scope.

## Development

```
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets
```

Mutating commands take an exclusive lock at `.folio/lock`, so two local CLI
processes cannot write at once. The lock directory ignores itself in Git.
Ticket updates can require a matching `--expect-updated-at` value to reject a
stale write. Sync is Git-only for now: `sync init` creates the repository,
`sync pull` rebases, `sync commit` stages everything, and `sync push` publishes.
`sync auto` is the one-shot automation path: it commits local changes, rebases
on the upstream, pushes, and aborts a conflicted rebase without pushing. With
no upstream it commits locally and reports that. Run it from cron, a launchd
agent or a scheduled task. iCloud remains an external transport over the same
files, with no conflict UI.
