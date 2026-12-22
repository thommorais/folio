# folio CLI

folio stores a project workspace as Markdown in a directory. The CLI is the
only interface. Every data command accepts `--json` for machine-readable output.

Exit codes: 0 ok, 1 other failure, 2 wrong command usage, 3 not found, 4 rejected
as invalid or in conflict.

## First run

```
folio init --agent claude     # writes a CLAUDE.md block
folio init --agent codex      # writes an AGENTS.md block
folio init --agent both
folio init --agent claude --hooks
```

## Find the workspace

Use `--root PATH`, set `FOLIO_ROOT`, or run from inside a workspace. The CLI
walks up to the nearest `folio.toml`.

## One write verb

```
folio note "Callback validates state." --project PROJECT --ticket TICKET
folio note "Provider quirks." --project PROJECT --title "Provider quirks"
folio note "Today." --project PROJECT
```

`note` infers the record kind: a ticket/plan note is a log, a title makes a
doc, and no target makes a journal. Pass `--kind` to override.

## Read before you work

```
folio resume PROJECT TICKET
folio resume PROJECT TICKET --compact
```

This prints the ticket, the latest handoff, accepted decisions, open children,
plans, docs, and recent logs. Read the handoff outcome first. It is `succeeded` when the previous
session finished its step and `failed` when it could not.

## Write as you work

```
folio log write "What changed and why" --project PROJECT --ticket TICKET
folio doc create "Provider quirks" --project PROJECT --ticket TICKET --body -
folio journal create "Shipped the nav" --project PROJECT --plan PLAN --external-ref JIRA-1
folio handoff write "State, next, traps" --project PROJECT --ticket TICKET --outcome succeeded
```

`journal create` records the Git branch and the open pull request of the current
folder. Pass `--branch` or `--pr` to set them, or an empty value to leave them out.

Use `-` to read a body from stdin. A handoff belongs to one ticket and requires
`--outcome succeeded|failed`. `failed` means the session could not finish, not
that the result was bad.

## Create and update work

```
folio ticket create "Title" --project PROJECT --priority high --size 3 --tags frontend,bug
folio ticket update PROJECT TICKET --note "Where it stands"
folio ticket update PROJECT TICKET --expect-updated-at 2026-12-03T12:00:00Z --note "Safe update"
folio ticket update PROJECT TICKET --assignee ana --due 2027-01-15 --depends-on OTHER
folio ticket update PROJECT TICKET --external-ref JIRA-1 --wayfinder research
folio ticket frontier PROJECT MAP
folio ticket list --project PROJECT --assignee ana
folio ticket resolve PROJECT TICKET "The answer" --detail -
folio ticket resolve PROJECT TICKET "Out of scope" --cancel
folio ticket children PROJECT TICKET
folio ticket history PROJECT TICKET
folio claim TICKET --project PROJECT --ttl-minutes 30
folio release TICKET --project PROJECT
```

An empty value clears `--assignee`, `--due`, `--external-ref`, `--wayfinder` and
`--depends-on`. `frontier` lists the children that can start: open or pending,
unassigned, and not waiting on an unfinished ticket.

`ticket create` also accepts `--status` and `--slug`. A cancelled ticket cannot be
reopened. Reopening a done ticket clears its answer.

`--expect-updated-at` rejects the write if the ticket changed since that
timestamp. Read the current value from `folio ticket show --json` first.

## Update other records

```
folio plan update PROJECT PLAN --status done
folio doc update PROJECT DOC --body -
folio journal update PROJECT ENTRY --ticket TICKET --branch BRANCH --pr URL
folio journal append PROJECT ENTRY -
folio knowledge create "Title" --symptom "What happened" --error "Exact text" --fix "What to do"
folio knowledge update NOTE --cause "Why" --verify "Proof" --source URL
folio project update PROJECT --description "What it is" --archive
```

Fields you do not pass keep their value. `--ticket ""` detaches a plan or an entry.
`--tags` and `--error` replace the whole list. An update with no fields exits 4.

## Rename and delete

```
folio ticket update PROJECT TICKET --slug new-slug
folio ticket delete PROJECT TICKET
folio plan delete PROJECT PLAN
folio doc delete PROJECT DOC
folio journal delete PROJECT ENTRY
folio log delete PROJECT LOG
folio knowledge delete NOTE
folio project delete PROJECT --yes
```

`doc`, `journal` and `knowledge` updates also accept `--slug`. A slug in use exits 4.
Deleting a ticket removes its logs, handoffs and resolution, and detaches every other
record. Deleting a plan removes its logs and detaches the rest. Prefer `--archive` to
hide a ticket. Only a deletion of committed files can be recovered from Git.

## Record feedback

```
folio feedback create PROJECT "Shorten this paragraph." --page / --issue TICKET
folio feedback message PROJECT FEEDBACK "Agreed."
folio feedback resolve PROJECT FEEDBACK
```

Feedback carries a page path, optional host/widget/anchor and a status. Use it
for page-anchored review notes. `resume` lists open feedback for the ticket.

## Record decisions

```
folio decision propose "Use Markdown" --project PROJECT --context "Why now" \
  --driver "Git" --option md=Markdown --option db=Database --chosen md \
  --why "Files are the smallest sync unit"
folio decision list --project PROJECT
folio decision accept PROJECT NUMBER
folio decision supersede PROJECT NUMBER --by NUMBER
folio decision from-interview PROJECT INTERVIEW QUESTION
folio decision history PROJECT NUMBER
folio decision export PROJECT
```

`decision export` writes each decision and an index to `docs/adr` in the current Git
repository, or to `--dir`. It rewrites its own files on each run and stops if another
file uses the same number. folio stays the source of truth.

`decision from-interview` turns an answered interview question into a proposed
decision and records the interview/question link.

A decision starts as `proposed`. Accept, reject, deprecate or supersede it
explicitly. Read accepted decisions before changing direction.

## Run an interview

```
folio interview create "Storage approach" --project PROJECT --issue TICKET
folio interview add-question PROJECT storage-approach "Where does state live?" \
  --body "Pick a source of truth." --option md=Markdown --option db=Database
folio interview answer PROJECT storage-approach q1 --option md
folio interview complete PROJECT storage-approach
folio interview history PROJECT storage-approach
folio interview term PROJECT storage-approach ADR "A decision record"
folio interview recommend PROJECT storage-approach q1 --option md --why Portable
folio interview message PROJECT storage-approach q1 "Keep files portable." --role agent
```

To run an interview in rounds:

1. Patch a round of questions, then tell the user to answer in the desktop app. Do not wait.
2. When the user says they answered, read `folio interview pending`.
3. Patch the replies and the next round, with `agent.handled` set to the last `seq` you read.
4. When no question is open, confirm the answer with the user, then finish.

```
folio interview patch PROJECT storage-approach <<'EOF'
{"terms":[{"term":"ADR","definition":"A decision record"}],
 "questions":[{"id":"q1","round":1,"title":"Where does state live?","durable":true,
   "options":[{"key":"a","text":"Files"},{"key":"b","text":"Database"}],
   "recommendation":{"option":"a","why":"Portable"},
   "thread":[{"body":"Files also work offline."}]}],
 "agent":{"handled":4}}
EOF
folio interview pending PROJECT storage-approach
folio interview finish PROJECT storage-approach "Files." --doc -
```

A patch merges questions by id and terms by name, and writes all of it or nothing. It
cannot write an answer, and it can only reply to a question that is answered or skipped.
Never invent an answer. Use `interview answer` only for an answer the user gave in chat.
`finish` refuses while a question is open. It resolves the ticket with the answer and the
doc, and proposes a decision for each answered question that you marked `durable`. Mark
only a choice that later work must respect.

An interview starts `active`. Add questions, answer or skip each one, then
complete it. `resume` lists active interviews and their open questions.

## Search and navigate

```
folio search "callback state" --project PROJECT
folio project list
folio ticket list --project PROJECT --status open,in_progress --priority high
folio journal list --project PROJECT --tags web --since 2026-01-31
folio handoff list --project PROJECT
folio tags --project PROJECT
```

Search covers tickets, plans, entries, decisions, interviews and knowledge.
Use `--kind decision,plan` (or `interview`, `feedback`, `ticket`, `doc`, etc.) and `--tags`
to narrow results. Several tags match only records that have all of them.

Each list takes `--limit` and `--offset`. Without `--limit` a list prints every row, and
`search` prints 100. When rows are left, folio says so on stderr with the next `--offset`.
`handoff list` leaves out done and cancelled tickets unless you pass `--all`.
Read `folio tags` before you add a new tag.

## Capture sessions

```
folio capture import --project PROJECT
folio capture watch --project PROJECT
folio capture hook session-start
folio capture hook stop
folio capture prune --before-days 90 --dry-run
folio capture status
folio stats
folio doctor
folio session list --project PROJECT
folio session show PROJECT SESSION
folio session attach PROJECT SESSION TICKET
folio session summarize PROJECT SESSION
folio session snapshot PROJECT SESSION
folio session blob PROJECT SESSION BLOB
```

Capture reads Claude Code transcripts locally. It does not send them anywhere;
`sync auto` commits the session files to Git. Raw transcripts stay in `.folio/`.
`capture watch` records a Git snapshot after a changed session; `session
snapshot` does it explicitly. `session summarize` writes a log or handoff.
Write content is stored as a blob; large files above 2 MB are truncated.

## Verify run logs

`folio-verify --ticket TICKET --folio-project PROJECT` calls `folio worklog
write`; the verify report becomes a log entry. `folio worklog write` is available
directly for other tools and prints the new entry id.

## Review findings

Pipe `folio-review findings REVIEW --format json` into
`folio review import --project PROJECT --ticket TICKET`. Each open finding
becomes a child ticket with severity, location and review metadata.

## Sync

The workspace is plain Markdown, so Git is optional transport.

```
folio sync status
folio sync init
folio sync pull
folio sync commit -m "session: oauth state"
folio sync push
folio sync auto
```

`sync auto` commits, rebases on the upstream and pushes in one step. With no
upstream it commits locally and reports that. Mutating commands take an
exclusive lock in `.folio/`. If a command fails with "workspace is locked", wait
for the other process to finish.

## Rules

- Read `resume` before changing a ticket.
- Write one fact per line, with `##` headings for sections.
- Never claim a verification result you did not run.
- Never claim a handoff was written when the command failed.
- Use `--json` when you need to parse output.
- Run `folio skills` to print this guide again.
