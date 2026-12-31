# Automatic capture

**Local-first implementation spec for recording agent sessions in folio**

Status: proposal · Depends on: [agent-value-and-solutions](agent-value-and-solutions.md) · Related: [UI redesign brief](../ui/redesign-brief.md)

**Implementation status (checked 2026-12-30).** The Rust CLI has
`folio capture import` (with `--since` and `--source claude|codex`),
`capture watch`, `capture status`, `capture prune`, `capture hook`,
`session list`, `session show`, `session attach`, `session summarize`,
`session snapshot`, `session blob`, `stats` and `doctor`. `init --hooks` installs
SessionStart, Stop, PreCompact and PostToolUse hooks. The parsers sit behind the
`CaptureSource` trait. Each project has a capture policy of `off`, `metadata` or
`full`, and the first import of a directory prints a consent notice. A snapshot
is taken at the end of each finished turn that used a file-touching tool. The
desktop app lists and replays sessions.

Not implemented:

- the generic JSONL adapter (section 11);
- redaction of token patterns in ordinary text (section 9);
- file blobs in turn snapshots, which record `git status` lines only (section 6);
- tool output blobs (section 9).

**Acceptance run (2026-12-30, release build, throwaway workspace).**

| Check | Result |
| --- | --- |
| Import | 92 Claude transcripts, 727 MB, in 8.7 s. A second run kept 92 sessions and 26293 events |
| Watch | A new line was visible in `session show` after 1.1 s |
| Diffs | `Write` content, `Edit` patch and a `Bash` change in the snapshot were present |
| Large session | 1004 output lines, `list` and `show` in under 0.1 s |
| Attach | The ticket was present in a fresh clone after sync, with no `.folio` file committed |
| Kill and resume | 92 sessions, 92 unique, no duplicate event sequence |
| `FOLIO_CAPTURE=0` | No workspace file changed |
| PostToolUse | 1.2 s on a 62 MB transcript, under the 2 s timeout |
| Codex | 88 sessions, 13089 events, in 4.5 s. 13 `guardian_review` rollouts are skipped |

---

## 1. Goal

Make folio record what an agent did **without the agent remembering to write it**,
starting with Claude Code's local transcripts and growing into hooks and other
agents.

The result should make every session:

- recorded once: prompts, replies, thinking (optional), tool calls, tool results
  and file edits;
- mapped to a folio project and, when possible, a ticket;
- readable later without the host's session history;
- convertible into a handoff or log for the next agent;
- portable through the Markdown workspace and Git.

It intentionally does **not** add a server, a database, authentication, a web UI,
realtime collaboration, share links or a CRDT. folio is a Rust CLI over local
Markdown files. Capture is another writer into that workspace.

The existing backend already stores projects, tickets, plans, decisions,
interviews, feedback, entries and knowledge. Capture adds sessions and session
events without changing the storage contract.

---

## 2. What we verified about Claude Code

Claude Code stores one append-only JSONL file per session:

```
~/.claude/projects/<encoded-cwd>/<sessionId>.jsonl
```

Observed on 2026-12-02:

- 35 sessions, 29 MB total, 15 project folders, files up to 4.1 MB.
- Newest session 2026-11-30; `~/.claude/.last-cleanup` was also 2026-11-30,
  which suggests Claude prunes old transcripts. folio becomes the long-term
  archive.
- `~/.claude.json` is configuration, not history. `~/.claude/backups` only backs
  up configuration.

Each line is a JSON object. Fields that matter:

| Field | Use |
| --- | --- |
| `type` | `user`, `assistant`, `system`, plus internal types to skip |
| `sessionId` | groups the file; repeated on every line |
| `uuid`, `parentUuid` | conversation tree; survives edits and rewinds |
| `timestamp` | RFC 3339 source time |
| `cwd`, `gitBranch` | project and branch mapping, per line |
| `isSidechain` | subagent / sidechain messages |
| `version` | Claude Code version, for parser compatibility |
| `message.role` | `user` or `assistant` |
| `message.content[]` | blocks: `text`, `thinking`, `tool_use`, `tool_result`, `image` |
| `tool_use.input` | the real tool input |
| `toolUseResult` | tool output on a separate line |
| `aiTitle` | generated session title |

Verified tool input shapes:

- `Write`: `{ file_path, content }`
- `Read`: `{ file_path }`
- `Bash`: `{ command, description }`
- `Edit`: expected `{ file_path, old_string, new_string, replace_all }`; handle it
  defensively because it was absent from the sampled sessions.
- MCP tools: their own object, for example `{ skills, title }`.

Internal line types to ignore: `session-owner`, `queue-operation`, `attachment`,
`atis-latch`, `cost-state`, `api-request`, `api-request-shape`,
`api-request-blob`, `last-prompt`, `tools-used`, `ai-title`, `system`.

`api-request-blob` contains whole request payloads keyed by hash. It is large,
duplicated and internal. Do not ingest it.

The schema is private and versioned (observed 2.1.293, 2.1.322, 2.1.326).
Whitelist fields, keep the raw line, skip unknown types and test against
fixtures.

---

## 3. Architecture

```
Claude Code JSONL                    future Codex / generic adapters
        │                                         │
        ▼                                         ▼
  CaptureSource adapter  ──►  normalized session + events
        │                              │
        │                              ├─ raw archive (gzip, local, .folio/)
        │                              └─ workspace session (Markdown + NDJSON)
        ▼
  folio capture import/watch
        │
        ▼
  folio CLI  ──►  Git sync (optional)
```

There is no HTTP API and no PocketBase. The CLI writes through the same
hexagonal ports as every other record:

| Crate | Responsibility |
| --- | --- |
| `folio-domain` | Session, event and blob value objects; ordering and validation |
| `folio-application` | `SessionStore`, `CaptureSource` ports; import/watch use cases |
| `folio-adapter-markdown` | Session Markdown, event NDJSON and blob files |
| `folio-adapter-claude` | Claude JSONL discovery, parsing, tailing and snapshots |
| `folio-cli` | `capture` and `session` commands |

The parser sits next to the transcript. The Markdown adapter remains the only
crate that writes workspace files. Raw archive files are local-only and ignored
by Git. A future CloudKit, iCloud or BaaS adapter can implement `SessionStore`
without touching the domain or the parser.

---

## 4. Local data model

### 4.1 Sessions

One Markdown file per source session:

```
projects/<project>/sessions/<source-session-id>.md
```

Claude Code sessions use the bare id. Other agents add their name, for example
`codex.<source-session-id>`. Events, blobs and the raw archive use the same name.

Frontmatter:

| Field | Type | Notes |
| --- | --- | --- |
| `schema` | number | File format version |
| `id` | text | folio ULID |
| `kind` | text | `session` |
| `project` | text | folio project id |
| `ticket` | text | optional folio ticket id |
| `agent` | text | `claude-code`, `codex`, `other` |
| `source_session_id` | text | Host id (`sessionId` for Claude) |
| `title` | text | `aiTitle` or first prompt, truncated |
| `cwd` | text | First observed working directory |
| `git_branch` | text | First observed branch |
| `git_base` | text | HEAD at session start when known |
| `model` | text | Last model observed, optional |
| `started_at` | date | First event time |
| `ended_at` | date | Last event time; empty while live |
| `status` | text | `live`, `ended`, `incomplete` |
| `event_count` | number | Denormalized for list output |
| `meta` | json | `{claude_version, tools, sidechains, imported, snapshot}` |

Unique: `(agent, source_session_id)` within a project. Re-importing the same
transcript updates the same file.

The body is a short, deterministic session summary. It is not the event log.

### 4.2 Events

Events are append-only NDJSON, not one Markdown file per event:

```
projects/<project>/sessions/<source-session-id>/events.ndjson
```

One JSON object per line:

```json
{
  "seq": 1,
  "kind": "message",
  "actor": "user",
  "at": "2026-11-30T16:00:00Z",
  "payload": {"role": "user", "text": "..."},
  "source_key": "uuid#0",
  "block_index": 0,
  "parent_uuid": null,
  "sidechain": false,
  "source_type": "user",
  "raw_hash": "sha256:..."
}
```

Why NDJSON rather than one file per event: a 1,000-event session would create
1,000 tiny Git objects and make `list` slow. NDJSON is append-only, diffable,
streamable and cheap to sync. The Markdown frontmatter remains the index.

Rules:

- `seq` is the ordering authority; never sort by `at` alone.
- Dedupe on `(seq, source_key)`.
- `source_key` is `<uuid>#<blockIndex>` for content blocks and `<uuid>#line` for
  line-level events. A single line can hold text, thinking and tool use; keying
  only by `uuid` would drop every block after the first.
- Payload is bounded and redacted; cap at 64 KB.
- `raw_hash` is for debugging, not for replay.

Event kinds:

| Kind | Payload |
| --- | --- |
| `session.start` | `{agent, cwd, branch, head, version}` |
| `session.end` | `{reason}` |
| `turn.start` | `{prompt, prompt_chars}` |
| `turn.end` | `{status, duration_ms}` |
| `message` | `{role, text, model?}` |
| `thinking` | `{text}` or `{omitted: true, chars}` |
| `tool.call` | `{name, input, input_chars, file_paths?}` |
| `tool.result` | `{ok, exit_code?, output, output_chars, truncated}` |
| `file.change` | `{path, op, patch?, after_blob?, before_blob?}` |
| `snapshot` | `{base_commit, dirty, files: [{path, blob, mode?}]}` |
| `commit` | `{sha, subject}` |
| `system` | `{text}`, truncated |

`op` is `write`, `edit`, `delete` or `rename`.

### 4.3 Blobs

Large content is content-addressed under the session:

```
projects/<project>/sessions/<source-session-id>/blobs/<sha256>
```

- Cap a single blob at 2 MB; above that record `{sha256, size, truncated: true}`
  and do not write the file.
- Dedupe within the session. Do not create a global cross-project store.
- The same bytes may legitimately appear in two projects; they are separate
  files.
- Unreferenced blobs may be pruned with the session.

### 4.4 Raw archive

Keep the original JSONL gzipped, local only:

```
.folio/capture/raw/<source-session-id>.jsonl.gz
```

`.folio/` is already ignored by Git. The archive lets a parser fix re-derive
events without asking the user to reinstall. `folio capture prune` removes it.

---

## 5. Claude transcript mapping

Read the file line by line. For each line:

1. Parse JSON. On failure, record `raw_hash` and skip; never abort a session.
2. Resolve `uuid`, `parentUuid`, `timestamp`, `cwd`, `gitBranch`,
   `isSidechain`, `version`. Skip lines with `isMeta: true`.
3. Dispatch on `type` and `message.content[]`. Give every emitted event its own
   `seq` and `source_key`.

| Source line | Emit | Notes |
| --- | --- | --- |
| first line of a session | `session.start` | First `cwd`/`gitBranch`; for import leave `git_base` empty and set `meta.imported = true` |
| `type=user`, text block | `message` (user) | One event per block with a stable sub-key |
| `type=user`, `toolUseResult` | `tool.result` | Join by `tool_use_id`, else `parentUuid`/`sourceToolAssistantUUID` |
| `type=user`, `tool_result` block | skip if the line has `toolUseResult` | Otherwise emit from the block |
| `type=assistant`, text block | `message` (assistant) | |
| `type=assistant`, thinking block | `thinking` | Only when capture is enabled |
| `type=user`, image block | `message` with `image_blob` | Inline bytes become a blob; cap 2 MB |
| `type=assistant`, `tool_use` | `tool.call` | Input is `block.input`; ignore `wireToolInputs` |
| `tool_use` named `Write` | `tool.call` + `file.change` | `op=write`, `after_blob`; redact ignored/secret paths |
| `tool_use` named `Edit` | `tool.call` + `file.change` | `op=edit`, patch from old/new strings |
| `tool_use` named `NotebookEdit` | `tool.call` + `file.change` | Treat like `Edit` |
| `tool_use` named `Bash` | `tool.call` | File effects come from snapshots |
| `type=system` | `system` | Truncate to 2 KB |
| `ai-title` / `aiTitle` | session title | No event |
| `tools-used` | session meta | No event |
| internal `api-request*`, `queue-operation`, `atis-latch`, `cost-state`, `last-prompt` | skip | Large and private |

### 5.1 Turns

Claude does not label turns explicitly. Derive them:

- `turn.start` after a user message that is not a tool result, using `promptId`
  when present.
- `turn.end` before the next user prompt.
- `seq` is file order. Store turn ranges in session `meta.turns` or materialize
  start/end events.

### 5.2 Sidechains

`isSidechain: true` marks a subagent conversation. Keep the events with
`sidechain=true` and the same `parentUuid`; do not create a separate session.

### 5.3 Timestamps

`timestamp` can be missing on internal lines. Fall back to the previous known
time. `seq` is the ordering authority.

---

## 6. File changes and snapshots

Per-edit events are exact for `Write` and `Edit`. They miss files changed by
`Bash`, generators and formatters. Two mechanisms cover the gap.

**Turn snapshot.** When a turn ends and a file-touching tool (`Write`, `Edit`,
`NotebookEdit`, `Bash`, or an MCP tool) ran since the last snapshot:

1. `git -C <cwd> rev-parse HEAD` for the base.
2. `git status --porcelain=v1` for tracked and untracked paths.
3. For each changed tracked file, read the file or diff and store a blob.
4. For untracked, non-ignored files, store a blob.
5. Emit `snapshot {base_commit, dirty, files[]}`.

Never capture gitignored files. Never read `.env` or common secret paths even
when tracked; record the path and `redacted: true`.

**Import-time limitation.** Backfill cannot reconstruct the old working tree.
Do not fabricate a snapshot. `capture watch` and the `stop` hook record
`{"turn_seq": N, "missing": true}` for a turn whose Git state is lost. Rely on
`Write`/`Edit` events for it.

Diff reconstruction:

- session diff = base commit → last snapshot;
- turn diff = snapshot N-1 → snapshot N;
- prefer snapshots for `Bash` changes and patches for exact edit attribution.

---

## 7. CLI and local operation

```
folio capture import [path] [--since 30d] [--project PROJECT] [--dry-run]
                            [--with-thinking] [--force]
folio capture watch [--project PROJECT] [--interval 1s] [--once]
folio capture status
folio capture prune [--before 90d]

folio session list [--project PROJECT] [--live]
folio session show SESSION
folio session attach SESSION TICKET
folio session summarize SESSION [--handoff]
```

- `import` scans `~/.claude/projects` by default or a given path/file. It prints
  the directories it will read once and stores consent in `.folio/capture.toml`.
  Import is idempotent.
- `watch` polls for changed files and re-imports them. Polling is acceptable; a
  filesystem watcher is optional.
- `session attach` links a session to a ticket.
- `session summarize` writes a log or draft handoff through the existing entry
  commands; it does not mutate the capture events.
- All commands support `--json`.

There is no `POST /sessions` and no server. `folio sync auto` (or a scheduled
`sync auto`) commits the Markdown and session files. Raw archives stay local.

---

## 8. Mapping sessions to projects and tickets

Project resolution, in order:

1. `--project` flag.
2. `FOLIO_PROJECT`.
3. The workspace `folio.toml` nearest to the transcript `cwd`.
4. If several projects could match, print them and do not guess.

Ticket resolution:

1. `FOLIO_TICKET` or `--ticket`.
2. The branch name matched against ticket slugs (`feat/<slug>`, `<slug>/...`).
3. If exactly one `in_progress` ticket exists in the project, use it.
4. Otherwise leave the session unattached; do not create a ticket.

At session end, derive one readable record:

- a `log` attached to the ticket with a short summary and the session id in
  `meta`;
- or a `handoff` with `--handoff`, whose `--outcome` defaults to `succeeded`;
  `failed` means the turn could not finish its step.

Raw events stay. The derived record is what `folio resume` and the next agent
read.

---

## 9. Privacy and retention

Defaults:

- Thinking: off; `--with-thinking` opts in, and the session stays opted in.
- Tool outputs: truncated to 8 KB in the event; a full output becomes a blob only
  under 64 KB.
- Files: never gitignored files, judged by the rules in the repository at import
  time (a file whose repository is gone cannot be judged and is kept); never `.env`, `*.pem`, `*.key`, `id_rsa*`,
  `.npmrc`, `.netrc`; redact obvious token patterns.
- Absolute paths: keep in local files; strip the home prefix from shared output.
- Raw archive: local only; `capture prune --before 90d`.
- Workspace session files: tracked by Git, so privacy is the project's Git
  visibility. Document this before enabling capture in a shared repository.
- Per-project policy: `off`, `metadata`, `full`.

Consent: `capture import`/`watch` print which directories are read, what is
stored locally and what will be committed. `FOLIO_CAPTURE=0` disables capture.

Transcripts contain untrusted text the agent read from the web or a repository.
Never render it as HTML. Keep tool output in code blocks.

---

## 10. Hooks (phase 2)

**Status (2026-12-30).** `init --hooks` installs `session-start`, `stop`,
`pre-compact` and `post-tool` through `folio hook <event>`. `stop` does not
record a handoff outcome from the turn: it always writes `succeeded`.

Add a folio Claude Code plugin. The repository's verify plugin already proves
the hook shape:

```json
{
  "hooks": {
    "SessionStart":  [{ "hooks": [{ "type": "command", "command": "folio capture hook session-start" }] }],
    "PostToolUse":   [{ "hooks": [{ "type": "command", "command": "folio capture hook post-tool" }] }],
    "Stop":          [{ "hooks": [{ "type": "command", "command": "folio capture hook stop" }] }],
    "PreCompact":    [{ "hooks": [{ "type": "command", "command": "folio capture hook pre-compact" }] }]
  }
}
```

Rules:

- The hook reads stdin, appends to the local session, tries one short sync, and
  exits 0.
- Hard 2 s timeout; silent on failure; `FOLIO_CAPTURE=0` disables.
- `session-start` may print a compact resume as host additional context, but
  keep capture and context injection separate in R1.
- `post-tool` covers every tool, including Bash and MCP; filter in the hook, not
  in the matcher.
- `stop` triggers a snapshot and a sync without blocking the turn, and records
  the handoff outcome: `succeeded` when the turn ended normally, `failed` only
  when it errored. Bad results on finished work are still `succeeded`.
- Hooks and the watcher dedupe by `source_key`, then `seq`.

The watcher remains the fallback for agents without hooks and for backfill.

---

## 11. Provider abstraction

Put the parser behind one Rust trait so Codex is an adapter, not a rewrite:

```rust
pub trait CaptureSource: Send + Sync {
    fn name(&self) -> &'static str;
    fn discover(&self, roots: &[PathBuf]) -> DomainResult<Vec<SessionRef>>;
    fn parse(&self, session: &SessionRef, options: ParseOptions)
        -> DomainResult<ParsedSession>;
    fn tail(&self, session: &SessionRef, after: u64)
        -> DomainResult<Vec<SessionEvent>>;
}
```

- `folio-adapter-claude`: JSONL discovery, parsing and tailing.
- `folio-adapter-codex`: later; same normalized session/event shape.
- `folio-adapter-generic`: JSONL for agents that emit `{role, content}` or
  `{tool, input, output}`.

Discover roots explicitly (`~/.claude/projects`, `~/.codex/...`). Never scan the
home directory broadly.

---

## 12. Terminal replay and future UI

R1 has no web UI. `folio session show` prints a bounded timeline and change
summary. A Tauri 2 desktop shell exists at `apps/desktop`, but it is a
read-only project and ticket scaffold. Session replay is not wired to it yet.
The data model supports that reader; the full session UI remains out of scope
for this backend.

If a UI is added later:

- list: title, agent, ticket, branch, started, duration, event count, live dot;
- detail: timeline of messages/tool calls/results, file-change chips,
  snapshots, sidechain groups;
- actions: attach to ticket, summarize, copy session id;
- no share links, no realtime collaboration, no editing a session.

---

## 13. R1 plan

Assumes one focused engineer.

### Week 1 — model and import

| Day | Deliverable |
| --- | --- |
| 1 | `session`/`session_event` domain types, `SessionStore` and `CaptureSource` ports, application use cases |
| 2 | Markdown session files, NDJSON event writer, blob store, raw archive |
| 3 | Claude parser with fixtures for Write/Edit/Bash/results/sidechains/duplicate tool results |
| 4 | `capture import`: discovery, parse, spool, idempotency, `--dry-run`, consent output |
| 5 | Import the real 35 sessions; verify zero duplicates on a second run |

### Week 2 — watch, snapshots, attach

| Day | Deliverable |
| --- | --- |
| 6 | `capture watch` polling/tailing, `capture status`, `capture prune` |
| 7 | Turn snapshots from Git, redaction and blob caps |
| 8 | Project/ticket mapping, `session attach`, `session list/show` |
| 9 | `session summarize` into log/handoff, `folio resume` display |
| 10 | Hook stubs, docs, `FOLIO_CAPTURE=0`, acceptance run |

### Acceptance

- [ ] `folio capture import` ingests the 35 existing sessions in under 60 s, and a
      second run adds zero duplicates.
- [ ] `capture watch` shows a new session event in `session show` within 3 s of a
      new line.
- [ ] A `Write` shows the exact content, an `Edit` shows a patch, and a `Bash`
      change appears in the turn snapshot.
- [ ] A 1,000-event session lists and pages without freezing the terminal.
- [ ] Attaching a session to a ticket survives a restart and a Git sync.
- [ ] Killing the importer mid-run and resuming produces no duplicates.
- [ ] `FOLIO_CAPTURE=0` leaves no trace.
- [ ] No session data is sent anywhere except the Git remote the workspace
      already uses.

---

## 14. Non-goals for R1

- Web UI, realtime subscriptions, share links, members and permissions.
- PocketBase, HTTP APIs or a hosted service.
- A replicated database or CRDT.
- Capturing files outside the project or gitignored files.
- Model calls during capture. Summaries are phase 2 and opt-in.
- Codex support; the port exists, the adapter comes after Claude is solid.
- Editing a session. Sessions are immutable; derived logs/handoffs are separate.
- A per-event Markdown file.

---

## 15. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Claude changes the JSONL schema | Whitelist fields, keep raw lines, skip unknown types, version the parser, fixture tests |
| Duplicate tool results (block + `toolUseResult`) | Dedupe rule in section 5; fixtures |
| Huge tool outputs | Truncate at ingest; blob only under a cap |
| Secrets in transcripts | Redaction, excluded paths, thinking off, local raw archive |
| Thousands of events bloat Git | NDJSON sidecar, bounded payloads, prune raw archive |
| Import maps to the wrong project | Explicit flag/env, show mapping in `--dry-run`, never guess |
| Capture feels like surveillance | Consent output, per-project policy, `FOLIO_CAPTURE=0`, local archive |
| Git remote exposes session data | Document that sessions are workspace files; capture policy `off`/`metadata` |
| Scope creep into UI or collaboration | R1 stops at local capture, session show and summarize |

---

## 16. Roadmap

1. **R1 (this spec):** local transcript import/watch, session files, NDJSON
   events, snapshots, attach and summarize.
2. **R2:** Claude Code hooks, draft handoff at session end, `folio resume`
   integration, `capture prune` policy.
3. **R3:** Codex adapter, terminal replay polish, verify/review evidence links.
4. **R4:** optional Tauri 2 reader over the same local files. The shell is
   scaffolded and read-only; the session reader is pending. No server and no
   share links.

The value is not the transcript itself. It is the structured record that lets
the next person or agent answer: what changed, what was decided, what was
verified, and what is still open.
