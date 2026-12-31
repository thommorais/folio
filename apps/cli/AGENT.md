# folio CLI

folio stores a project workspace as Markdown in a directory. The CLI is the
only interface. Every data command accepts `--json` for machine-readable output.

Exit codes: 0 ok, 1 other failure, 2 wrong command usage, 3 not found, 4 rejected
as invalid or in conflict, 141 the program that reads the output closed it early.
After 141, a record that folio already wrote stays saved.

## First run

```
folio init --agent claude     # writes a CLAUDE.md block
folio init --agent codex      # writes an AGENTS.md block
folio init --agent both
folio init --agent claude --hooks
folio init --project PROJECT --agent claude --hooks   # run in the code repository
```

With `--project`, `init` finds the project by slug, id or name, or creates it,
and binds the current folder. A name that several projects share is refused. When that folder is outside the workspace, the agent block and the hooks
go there. The hooks go in `.claude/settings.local.json`, which holds local paths:
do not commit it.

`--git` adds a `post-commit` hook that records each commit on the captured
session of the agent that made it. It records nothing for your own commits, or
before the session is first captured. `--force` replaces a `post-commit` hook
folio did not write.

## Find the workspace

Use `--root PATH`, set `FOLIO_ROOT`, or run from inside a workspace. The CLI
walks up to the nearest `folio.toml`.

## Select the project

```
folio use PROJECT --here      # binds this folder and everything below it
eval "$(folio use PROJECT)"   # selects it for this shell
folio use                     # shows the current project
```

The commands below use the selected project. `--project PROJECT` (or `-p`) selects
another one for a single command. The option wins over `FOLIO_PROJECT`, which wins over
the folder binding. Without any of them, a command that needs a project exits 2.
`search` and `session list` cover every project with `--all`, or when none is selected.

## Name a record

An id needs no project: `folio ticket show ID` finds the ticket in any project.
A slug needs `--project`, `FOLIO_PROJECT` or a folder binding, unless only one
project has that slug. `--project` takes a slug, an id or `client/domain/slug`.
`--assignee me` is the Git email of the workspace.

## One write verb

```
folio note "Callback validates state." --ticket TICKET
folio note "Provider quirks." --title "Provider quirks"
folio note "State and next step." --ticket TICKET --outcome succeeded
folio note "The answer." --ticket TICKET --resolve
folio note "Today."
```

`note` infers the record kind: a ticket/plan note is a log, a title makes a
doc, and no target makes a journal. `--outcome` makes a handoff. Pass `--kind`
to override. `--resolve` closes the ticket with the note as its answer, with the
same checks as `ticket resolve`.

## Read before you work

```
folio resume
folio resume TICKET
folio resume TICKET --compact
```

Without a ticket, `resume` prints the project: its goal, how many tickets are done,
what is in progress, what is blocked and by what, the open features, and the 3 tickets
to start next. A feature is a ticket with children. A ticket can start when it is open
or pending, has no assignee, and has no unfinished blocker or child. The order is
priority, then how many tickets wait on it, then size, then age. A ticket takes the
highest priority among the tickets that wait on it, so set `--depends-on` and `--size`.

With a ticket, it prints the ticket, the latest handoff (with the last written one beside it
when the latest is a draft), accepted decisions, open children,
plans, docs, and recent logs. For a ticket with children it also counts the finished
ones and lists the next 3 to start. Read the handoff outcome first. It is `succeeded` when the previous
session finished its step and `failed` when it could not.
A project updated with `--require-verify` refuses `done` until verify runs after
the last written handoff cover every check and the latest result of each check
is not a failure. One full run is enough. Scoped runs count when together they
cover `types`, `lint`, `test`, `ui` and `security`. A check that is not
configured counts as covered when a run asked for it. `--force "why"` closes it anyway and
records the reason. `interview finish` closes a question ticket without
a verify run, and the ticket history names the interview.
`--compact` ends with `## Evidence`: the latest verify run and the open review
findings.

## Write as you work

```
folio log write "What changed and why" --ticket TICKET
folio doc create "Provider quirks" --ticket TICKET --body -
folio journal create "Shipped the nav" --plan PLAN --external-ref JIRA-1
folio handoff write "State, next, traps" --ticket TICKET --outcome succeeded
```

`journal create` records the Git branch and the open pull request of the current
folder. Pass `--branch` or `--pr` to set them, or an empty value to leave them out.

`folio stop TICKET --outcome succeeded -` writes a handoff with the branch,
commit and pull request of the current folder. It refuses uncommitted changes
unless you pass `--allow-dirty`.

Without a note, `folio stop` builds one from the checkout, the last handoff and
the open children:

```
folio stop TICKET --outcome succeeded --draft   # print it, write nothing
folio stop TICKET --outcome succeeded --yes     # write it as finished
folio stop TICKET --outcome succeeded --auto    # write it marked as a draft
```

`folio hook stop` runs `--auto` at the end of each turn. It uses the ticket on which
this session last wrote a handoff, unless the session ran `session start` after that.
Without such a handoff, it uses the ticket that `session start` would pick. It does
nothing when no ticket resolves or when the session already wrote its own handoff.

`folio hook pre-compact` writes a checkpoint work log before the host compacts
the context: the latest verify run, open interview questions and the files
touched.

`--auto` accepts uncommitted changes and records them. A second run in the same
session updates that draft. `--from TRANSCRIPT` adds the last message of a Claude
transcript.

Use `-` to read a body from stdin. A handoff belongs to one ticket and requires
`--outcome succeeded|failed`. `failed` means the session could not finish, not
that the result was bad.

## Create and update work

```
folio ticket create "Title" --priority high --size 3 --tags frontend,bug
folio ticket update TICKET --note "Where it stands"
folio ticket update TICKET --expect-updated-at 2026-12-03T12:00:00Z --note "Safe update"
folio ticket update TICKET --assignee ana --due 2027-01-15 --depends-on OTHER
folio ticket update TICKET --external-ref JIRA-1 --wayfinder research
folio ticket frontier MAP
folio ticket list --assignee ana
folio ticket resolve TICKET "The answer" --detail -
folio ticket resolve TICKET "Out of scope" --cancel
folio ticket children TICKET
folio ticket history TICKET
folio claim TICKET --ttl-minutes 30
folio release TICKET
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
folio plan update PLAN --status done
folio doc update DOC --body -
folio journal update ENTRY --ticket TICKET --branch BRANCH --pr URL
folio journal append ENTRY -
folio knowledge create "Title" --symptom "What happened" --error "Exact text" --fix "What to do"
folio knowledge update NOTE --cause "Why" --verify "Proof" --source URL
folio project update PROJECT --description "What it is" --archive
```

Fields you do not pass keep their value. `--ticket ""` detaches a plan or an entry.
`--tags` and `--error` replace the whole list. An update with no fields exits 4.

## Rename and delete

```
folio ticket update TICKET --slug new-slug
folio ticket delete TICKET
folio plan delete PLAN
folio doc delete DOC
folio journal delete ENTRY
folio log delete LOG
folio knowledge delete NOTE
folio project delete PROJECT --yes
```

`doc`, `journal` and `knowledge` updates also accept `--slug`. A slug in use exits 4.
Deleting a ticket removes its logs, handoffs and resolution, and detaches every other
record. Deleting a plan removes its logs and detaches the rest. Prefer `--archive` to
hide a ticket. Only a deletion of committed files can be recovered from Git.

## Record feedback

```
folio feedback create "Shorten this paragraph." --page / --issue TICKET
folio feedback message FEEDBACK "Agreed."
folio feedback resolve FEEDBACK
```

Feedback carries a page path, optional host/widget/anchor and a status. Use it
for page-anchored review notes. `resume` lists open feedback for the ticket.

## Record decisions

```
folio decision propose "Use Markdown" --context "Why now" \
  --driver "Git" --option md=Markdown --option db=Database --chosen md \
  --why "Files are the smallest sync unit"
folio decision list
folio decision accept NUMBER
folio decision supersede NUMBER --by NUMBER
folio decision from-interview INTERVIEW QUESTION
folio decision history NUMBER
folio decision export
```

`decision export` writes each decision and an index to `docs/adr` in the current Git
repository, or to `--dir`. It rewrites its own files on each run and stops if another
file uses the same number. folio stays the source of truth.

`decision from-interview` turns an answered interview question into a proposed
decision and records the interview/question link.

A decision starts as `proposed`. Accept, reject, deprecate or supersede it
explicitly. Read accepted decisions before changing direction.

## Link, distill and synthesize

```
folio link add NEW replaces OLD --reason "why"
folio link list RECORD
folio search "term" --as-of 2026-12-01
folio distill SESSION --candidates candidates.json
folio crystal propose "Title" --body - --source DOC --source DOC --source ADR-1
folio crystal list
folio flags
folio pin RECORD
folio context
```

Link kinds are `replaces`, `enriches`, `confirms` and `challenges`. `distill`
writes nothing until you add `--apply`: show the preview to the user first. A
person confirms or dismisses a crystal. To move a project, run
`folio export --dir FOLDER`, then `folio import FOLDER` in the other workspace.
Imported rules are held: `folio rule held` lists them. Only a person decides to run
`folio rule accept DOC`. A decision replaces another through `folio decision supersede`,
not through a link.

## Run an interview

```
folio interview create "Storage approach" --issue TICKET
folio interview add-question storage-approach "Where does state live?" \
  --body "Pick a source of truth." --option md=Markdown --option db=Database
folio interview answer storage-approach q1 --option md
folio interview complete storage-approach
folio interview history storage-approach
folio interview term storage-approach ADR "A decision record"
folio interview recommend storage-approach q1 --option md --why Portable
folio interview message storage-approach q1 "Keep files portable." --role agent
```

To run an interview in rounds:

1. Patch a round of questions, then tell the user to answer in the desktop app. Do not wait.
2. When the user says they answered, read `folio interview pending`.
3. Patch the replies and the next round, with `agent.handled` set to the last `seq` you read.
4. When no question is open, confirm the answer with the user, then finish.

```
folio interview patch storage-approach <<'EOF'
{"terms":[{"term":"ADR","definition":"A decision record"}],
 "questions":[{"id":"q1","round":1,"title":"Where does state live?","durable":true,
   "options":[{"key":"a","text":"Files"},{"key":"b","text":"Database"}],
   "recommendation":{"option":"a","why":"Portable"},
   "thread":[{"body":"Files also work offline."}]}],
 "agent":{"handled":4}}
EOF
folio interview pending storage-approach
folio interview finish storage-approach "Files." --doc -
```

A patch merges questions by id and terms by name, and writes all of it or nothing. It
cannot write an answer, and it can only reply to a question that is answered or skipped.
Never invent an answer. Use `interview answer` only for an answer the user gave in chat.
`finish` refuses while a question is open. It proposes a decision for each answered
question that you marked `durable`. Mark only a choice that later work must respect.
On a question ticket (wayfinder `research`, `prototype` or `grilling`) it resolves the
ticket with the answer and the doc. Every other ticket keeps its status: the answer and
the doc become a doc on the ticket, and you close the ticket when the work is done.

An interview starts `active`. Add questions, answer or skip each one, then
complete it. `resume` lists active interviews and their open questions.

## Search and navigate

```
folio search "callback state"
folio project list
folio ticket list --status open,in_progress --priority high
folio journal list --tags web --since 2026-01-31
folio handoff list
folio tags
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
folio hook session-start
folio hook stop
folio capture prune --before-days 90 --dry-run
folio capture status
folio stats --since 30d
folio doctor
folio session start --ticket TICKET
folio session end
folio session list
folio session show SESSION
folio session attach SESSION TICKET
folio session summarize SESSION
folio session snapshot SESSION
folio session blob SESSION BLOB
```

`folio stats` counts resumes and claim conflicts only when they are recorded.
`FOLIO_USAGE=1` records them in `.folio/usage.ndjson`. It is off by default and
never synced.

`session start` picks the ticket from `--ticket`, `FOLIO_TICKET`, the ticket this
checkout already started, the branch name, or the only `in_progress` ticket. It
remembers the choice for the checkout and prints the compact resume. `folio resume`
does not change that choice: it warns when the checkout is bound to another ticket. Run
`session start --ticket TICKET` when you change ticket. `session start` does not
guess between several tickets. When none resolves, the session-start hook says how to
bind one and prints a short project overview: the goal, the counts, what is in
progress, what is blocked, and the next 3 tickets. Rules and pins come first when the
space is short. `folio resume` prints the full overview. `session end` forgets the
choice.

Capture reads Claude Code transcripts locally. It does not send them anywhere;
`sync auto` commits the session files to Git. Raw transcripts stay in `.folio/`.
`capture watch` records a Git snapshot after a changed session; `session
snapshot` does it explicitly. `session summarize` writes a log or handoff.
Write content is stored as a blob; large files above 2 MB are truncated.

## Verify run logs

`folio-verify --ticket TICKET --folio-project PROJECT` calls `folio worklog
write`; the verify report becomes a log entry. `folio worklog write` is available
directly for other tools and prints the new entry id.
`folio-verify` also passes `--run-id`, `--passed`, `--failed` and `--checks`,
which the log keeps in its metadata with `source = folio-verify`. `--checks`
gives the result of each check the run covered, such as `types=pass,test=fail`.
A run without it counts as a run of every check.
`--ran-at` gives the time of a run whose log is written later. A late log does
not replace the result of a newer run.

## Review findings

Pipe `folio-review findings REVIEW --format json` into
`folio review import --ticket TICKET`. Each open finding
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
