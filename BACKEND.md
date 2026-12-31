# folio local backend

A local-first folio backend that stores projects, tickets, plans, entries and
knowledge as Markdown files. The CLI is the only interface in this crate set.
Every data command accepts `--json` for agents and scripts, and `folio skills` prints
the agent guide.

## Architecture

The code is split into crates with dependencies pointing inward.

| Crate | Responsibility | Depends on |
| --- | --- | --- |
| `folio-domain` | Entities, value objects, validation and domain errors | `chrono`, `slug`, `thiserror` |
| `folio-application` | Ports and use cases | `folio-domain` |
| `folio-adapter-markdown` | Markdown, filesystem and workspace lock implementation of the ports | `folio-domain`, `folio-application` |
| `folio-adapter-git` | Git implementation of the sync port, the commit history for handoffs, the work tree state for snapshots and the gitignore check | `folio-domain`, `folio-application` |
| `folio-adapter-claude` | Claude Code transcript discovery, parsing and tailing | `folio-domain` |
| `folio-bootstrap` | Composition root of the CLI and the desktop app: Markdown store, git user, clock and ids | `folio-domain`, `folio-application`, `folio-adapter-markdown`, `folio-adapter-git` |
| `folio-cli` | Terminal interface | all |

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
folio use [PROJECT] [--here] [--clear]
folio status
folio stats
folio doctor

folio project create NAME [--description TEXT]
folio project list
folio project show PROJECT
folio project rename PROJECT NAME
folio project update PROJECT [--name NAME] [--description TEXT]
                      [--archive|--unarchive]
folio project delete PROJECT --yes

folio ticket create TITLE [--body TEXT] [--priority low|medium|high]
                     [--size 1|2|3|5|8] [--status STATUS] [--parent TICKET]
                     [--plan PLAN] [--depends-on TICKET] [--assignee WHO]
                     [--due DATE] [--tags a,b] [--note TEXT] [--slug SLUG]
                     [--external-ref REF]
                     [--wayfinder map|research|prototype|grilling|task]
folio ticket list [--status open,in_progress] [--priority PRIORITY]
                   [--parent TICKET] [--plan PLAN] [--assignee WHO]
                   [--tags a,b] [--query TEXT] [--all] [--archived]
folio ticket show TICKET
folio ticket update TICKET [--title TEXT] [--body TEXT] [--status STATUS]
                     [--priority PRIORITY] [--size N] [--note TEXT] [--tags a,b]
                     [--parent TICKET|--clear-parent] [--plan PLAN|--clear-plan]
                     [--depends-on TICKET] [--assignee WHO] [--due DATE]
                     [--slug SLUG] [--external-ref REF] [--wayfinder KIND]
                     [--expect-updated-at RFC3339] [--archive|--unarchive]
folio ticket resolve TICKET ANSWER [--detail TEXT|-] [--cancel]
folio ticket children TICKET [--all]
folio ticket frontier TICKET
folio ticket brief TICKET [--recent-journal N]
folio ticket history TICKET
folio ticket delete TICKET

folio claim TICKET [--ttl-minutes 30] [--session ID] [--force]
folio release TICKET
folio claims

folio plan create TITLE [--goal TEXT] [--ticket TICKET]
                   [--status draft|active|done|abandoned] [--tags a,b]
folio plan list [--status STATUS] [--ticket TICKET]
folio plan show PLAN
folio plan update PLAN [--title TEXT] [--goal TEXT] [--status STATUS]
                   [--ticket TICKET] [--tags a,b]
folio plan delete PLAN

folio doc create TITLE [--body TEXT|-] [--ticket TICKET] [--plan PLAN]
                 [--slug SLUG] [--tags a,b]
folio doc list [--ticket TICKET] [--plan PLAN] [--query TEXT] [--tags a,b]
               [--since DATE] [--until DATE]
folio doc show ENTRY
folio doc append ENTRY SECTION
folio doc update ENTRY [--title TEXT] [--body TEXT] [--slug SLUG]
                 [--ticket TICKET] [--tags a,b]
folio doc delete ENTRY

folio journal create TITLE [--body TEXT|-] [--ticket TICKET] [--plan PLAN]
                      [--slug SLUG] [--tags a,b] [--branch BRANCH] [--pr PR]
                      [--external-ref REF]
folio journal list [--ticket TICKET] [--plan PLAN] [--query TEXT] [--tags a,b]
                   [--branch BRANCH] [--external-ref REF] [--since DATE]
                   [--until DATE]
folio journal show ENTRY
folio journal append ENTRY SECTION
folio journal update ENTRY [--title TEXT] [--body TEXT] [--slug SLUG]
                     [--ticket TICKET] [--tags a,b] [--branch BRANCH] [--pr PR]
                     [--external-ref REF]
folio journal delete ENTRY

folio log write BODY|- (--ticket TICKET|--plan PLAN) [--tags a,b]
folio log list [--ticket TICKET] [--plan PLAN] [--query TEXT]
folio log delete LOG

folio worklog write BODY|- [--ticket TICKET|--plan PLAN]
folio worklog list [--ticket TICKET] [--plan PLAN] [--query TEXT]
folio worklog delete LOG

folio note BODY|- [--ticket TICKET] [--plan PLAN]
                  [--kind auto|log|journal|doc|handoff|resolution]
                  [--title TITLE] [--tags a,b] [--outcome succeeded|failed]

folio handoff write BODY|- --ticket TICKET
                  --outcome succeeded|failed [--tags a,b]
folio handoff list [--ticket TICKET] [--all]
folio handoffs [--ticket TICKET] [--all]

folio resume [TICKET] [--compact]
folio stop TICKET NOTE|- --outcome succeeded|failed [--allow-dirty]

folio search QUERY [--all] [--kind KIND] [--tags a,b]
folio tags

folio knowledge create TITLE [--body TEXT|-] [--slug SLUG] [--tags a,b]
                       [--symptom TEXT] [--error TEXT] [--cause TEXT]
                       [--fix TEXT] [--verify TEXT] [--source REF]
folio knowledge list [--query TEXT] [--tags a,b]
folio knowledge show NOTE
folio knowledge update NOTE [--title TEXT] [the options of create]
folio knowledge delete NOTE

folio decision propose TITLE [--context TEXT]
                      [--driver TEXT] [--option KEY=TEXT] [--chosen KEY]
                      [--outcome TEXT] [--why TEXT] [--positive TEXT]
                      [--negative TEXT] [--link URL] [--issue TICKET]
                      [--interview INTERVIEW] [--question ID]
                      [--created-by WHO] [--slug SLUG]
folio decision from-interview INTERVIEW QUESTION [--created-by WHO]
folio decision revise NUMBER TITLE [--context TEXT] [--driver TEXT]
                      [--option KEY=TEXT] [--chosen KEY] [--outcome TEXT]
                      [--why TEXT] [--positive TEXT] [--negative TEXT]
                      [--link URL]
folio decision list [--status proposed|accepted|rejected|deprecated|superseded]
                    [--query TEXT]
folio decision show NUMBER
folio decision accept NUMBER
folio decision reject NUMBER
folio decision deprecate NUMBER
folio decision supersede NUMBER --by NUMBER
folio decision history NUMBER
folio decision export [--dir DIR]

folio interview create TOPIC [--issue TICKET] [--created-by WHO]
folio interview list [--status active|completed|abandoned]
folio interview show INTERVIEW
folio interview add-question INTERVIEW TITLE [--body TEXT]
                         [--option KEY=TEXT] [--dep QUESTION] [--round N]
folio interview answer INTERVIEW QUESTION (--option KEY|--text TEXT)
folio interview skip INTERVIEW QUESTION
folio interview pending INTERVIEW
folio interview patch INTERVIEW
folio interview complete INTERVIEW
folio interview finish INTERVIEW ANSWER --doc TEXT|- [--created-by WHO]
folio interview history INTERVIEW
folio interview term INTERVIEW TERM DEFINITION [--avoid SYNONYM]
folio interview recommend INTERVIEW QUESTION --option KEY [--why TEXT]
folio interview message INTERVIEW QUESTION TEXT [--role agent|user]

folio feedback create [CONTENT] [--page PATH] [--host HOST] [--kind doc|thread]
                        [--widget-id ID] [--xpath XPATH] [--x X] [--y Y]
                        [--issue TICKET] [--author WHO]
folio feedback list [--status open|resolved|dismissed]
folio feedback show FEEDBACK
folio feedback message FEEDBACK TEXT [--author WHO]
folio feedback correction FEEDBACK TEXT [--author WHO]
folio feedback resolve FEEDBACK
folio feedback dismiss FEEDBACK
folio feedback correction-resolve FEEDBACK CORRECTION

folio review import --ticket TICKET [--review ID] [--all]

folio capture import [PATH] [--dry-run] [--with-thinking] [--force]
folio capture watch [PATH] [--interval SECONDS] [--once] [--with-thinking]
folio hook EVENT
folio session start [--ticket TICKET]
folio session end
folio stop TICKET --outcome succeeded|failed (NOTE | --draft | --auto | --yes) [--from TRANSCRIPT]
folio capture prune [--before-days 90] [--dry-run]
folio capture status

folio session list [--all] [--live]
folio session show SESSION
folio session attach SESSION TICKET
folio session summarize SESSION [--handoff] [--outcome succeeded|failed]
folio session snapshot SESSION
folio session blob SESSION BLOB

folio sync status
folio sync init
folio sync pull
folio sync commit -m MESSAGE
folio sync push
folio sync auto [-m MESSAGE]

folio skills
```

Every command that works in a project takes `--project PROJECT` or `-p PROJECT`. Without it
the project comes from `FOLIO_PROJECT`, then from the folder binding that `folio use PROJECT
--here` writes to `.folio/bindings.json`.

The `list` commands, `handoffs` and `search` also take `--limit N` and `--offset N`. `project list`
and `session list` do not.

`--root` selects the workspace and defaults to walking up from the current
directory to the nearest `folio.toml`. `-` reads a body from stdin. Search
covers tickets, plans, entries, decisions, interviews, feedback and knowledge.
`session` takes a source session id or a folio session id.

## JSON output

Add `--json` to any command. Lists return arrays; single records return objects;
errors go to stderr as `{"error": "..."}`. Examples:

```
folio ticket show oauth-callback --json
folio ticket list --json
folio resume oauth-callback --json
folio search replay --json
folio search replay --kind decision --json
folio sync status --json
```

The agent guide is in `apps/cli/AGENT.md` and is printed by
`folio skills` (`folio guide` is an alias).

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

Sessions of other agents have the agent name in front: `codex.<source-session-id>`.
When two agents share a session id, `session` commands need the folio id.

The parser keeps messages, tool calls, tool results, file changes, system
messages and optional thinking. Internal Claude line types, `isMeta` lines and
duplicate `tool_result` blocks are skipped. Tool output is bounded; secret paths
and gitignored files are redacted. A session captured once with `--with-thinking` keeps its
thinking on every later import, hooks included. `capture watch` polls and re-imports changed transcripts.

A session resolves its project explicitly (`--project`) or from the only
project in the workspace. Its ticket is resolved from `FOLIO_TICKET`, a branch
slug such as `feat/<ticket>` or the single in-progress ticket. `session attach`
sets it later.

`capture status` reports session, event and raw-archive counts. All capture and
session commands support `--json`.

`session summarize` writes a deterministic log or handoff from the session and
updates the same entry on a second run. `session snapshot` records the current
Git HEAD/status as a snapshot event. `capture watch` takes a Git snapshot after
importing a changed session, one for each finished turn that touched files. A turn
whose Git state is lost, because a later turn changed files, the turn is old or its folder has no repository,
gets `{"turn_seq", "missing": true}` instead. Snapshots are preserved across re-imports, and
`turn_seq` follows its turn when the events get new numbers. It is `null` when the turn is
no longer in the transcript. `session blob`
prints a stored blob by hash.

`hook` reads a Claude hook payload on stdin. `capture hook` is an alias for it.
`session-start` prints compact ticket context, or a short project overview when no
ticket is bound. `pre-compact` and `stop` import the
transcript and take a snapshot, and `stop` marks the session ended and writes or
updates a draft handoff keyed by the session id. `post-tool` imports the
transcript after a file-touching tool, with a 2 s timeout and no snapshot. Hooks
are silent on failure and disabled with `FOLIO_HOOKS=0` or `FOLIO_CAPTURE=0`.
`folio init --agent claude --hooks` merges `SessionStart`, `Stop`, `PreCompact`
and `PostToolUse` hooks into the Claude settings; existing settings and unrelated
hooks are preserved.

`capture import` and `capture watch` read Claude Code transcripts, or Codex
sessions with `--source codex`. `import --since 30d` skips older transcripts.
The first run on a directory prints what is read and what is committed, and
records that in `.folio/capture.toml`. Consent covers the directories below it.
`watch` prints the notice again when the policy changes. Hooks return the notice as
`systemMessage`. Claude Code discards that field for `PreCompact`, so `pre-compact`
imports nothing until another command or hook has shown the notice. `project update P --capture off|metadata|full`
sets what a project stores. `metadata` keeps the session record without events,
blobs or the raw archive.

`capture prune` removes local raw archives older than the cutoff; it does not
delete sessions or Git-tracked events. `stats` summarizes the workspace and
`doctor` checks workspace, Git, agent blocks and capture health.

Calls and results that name a secret path (`.env`, `*.pem`, `*.key`, `id_rsa*`,
`.npmrc`, `.netrc`) are redacted. Token patterns in ordinary text are not.

Sharing, a web reader and realtime are out of scope.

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
