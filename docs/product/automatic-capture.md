# Automatic capture

**Implementation spec for recording agent sessions in folio**

Status: proposal · Depends on: [agent-value-and-solutions](agent-value-and-solutions.md) · Related: [UI redesign brief](../ui/redesign-brief.md)

---

## 1. Goal

Make folio record what an agent did **without the agent remembering to write it**,
starting with Claude Code's local transcripts and growing into hooks and other
agents.

The result should feel close to Delta's core loop:

- every session is recorded: prompts, replies, thinking (optional), tool calls,
  tool results and file edits;
- every session maps to a folio project, and optionally to a ticket;
- the session is replayable in the UI with a timeline and per-turn changes;
- a session can be shared read-only, and attached to a ticket or turned into a
  handoff/log;
- a second agent or person can pick it up from the recorded state.

It intentionally does **not** build a replicated database, a CRDT, an editor, or
live co-editing. Those are Delta's hard core and a multi-year effort. This spec
gets capture, replay, share and cold handoff — the 80% users feel first.

---

## 2. What we verified about Claude Code

On this machine, Claude Code stores one append-only JSONL per session:

```
~/.claude/projects/<encoded-cwd>/<sessionId>.jsonl
```

Observed on 2026-12-02:

- 35 sessions, 29 MB total, 15 project folders, files up to 4.1 MB.
- Newest session 2026-11-30; `~/.claude/.last-cleanup` also 2026-11-30, which
  suggests Claude prunes old transcripts (confirm against the installed
  version). folio becomes the long-term archive.
- `~/.claude.json` is configuration, not history (one project entry, no
  `history` array). `~/.claude/backups` only backs up config.

Each line is a JSON object. The fields that matter:

| Field | Use |
| --- | --- |
| `type` | `user`, `assistant`, `system`, plus internal types to skip |
| `sessionId` | groups the file; also inside every line |
| `uuid`, `parentUuid` | conversation tree; survives edits and rewinds |
| `timestamp` | RFC 3339 source time |
| `cwd`, `gitBranch` | project and branch mapping, per line |
| `isSidechain` | subagent / sidechain messages |
| `version` | Claude Code version, for parser compatibility |
| `message.role` | `user` or `assistant` |
| `message.content[]` | blocks: `text`, `thinking`, `tool_use`, `tool_result`, `image` |
| `tool_use.input` | the real tool input (see below) |
| `toolUseResult` | tool output, on a separate line |
| `aiTitle` | generated session title |

Verified tool input shapes:

- `Write`: `{ file_path, content }`
- `Read`: `{ file_path }`
- `Bash`: `{ command, description }`
- `Edit`: expected `{ file_path, old_string, new_string, replace_all }` (not
  present in the sampled sessions; the parser must handle it defensively).
- MCP tools: their own object (e.g. `{ skills, title }`).

Internal line types seen and to be ignored: `session-owner`,
`queue-operation`, `attachment` (environment snapshot), `atis-latch`,
`cost-state`, `api-request`, `api-request-shape`, `api-request-blob`,
`last-prompt`, `tools-used`, `ai-title`, `system`.

`api-request-blob` contains whole request payloads keyed by hash. It is large,
duplicated and internal — do not ingest it.

The schema is private and versioned (observed 2.1.293, 2.1.322, 2.1.326).
Design for churn: whitelist fields, keep the raw line, skip unknown types.

---

## 3. Architecture

```
Claude Code JSONL                         Codex / other (later)
        │                                         │
        ▼                                         ▼
  transcript parser  ──►  normalized events  ◄──  parser adapter
        │                     │
        │                     ├─ raw archive (gzip, local)
        │                     └─ local spool (SQLite)
        │                             │
        │                             │ batched, idempotent
        ▼                             ▼
  folio capture import/watch    POST /api/folio/sessions/{id}/events
                                      │
                                      ▼
                              PocketBase collections
                              sessions · session_events · blobs
                                      │
                         ┌────────────┴────────────┐
                         ▼                         ▼
                realtime subscription        REST reads
                         │                         │
                         └────────► folio UI ◄─────┘
```

The server stays dumb: it stores sessions, ordered events and content-addressed
blobs. All parsing lives on the client, next to the transcript.

---

## 4. Normalized data model

### 4.1 `sessions`

| Field | Type | Notes |
| --- | --- | --- |
| `id` | text | PocketBase id, server-generated |
| `project` | relation → projects | Required; resolved from `cwd` and the directory binding |
| `ticket` | relation → issues | Optional; resolved or attached later |
| `owner` | relation → users | Required; the importing user |
| `agent` | select | `claude-code`, `codex`, `other` |
| `source_session_id` | text | Host id (`sessionId` for Claude) |
| `title` | text | `aiTitle` or first prompt, truncated |
| `cwd` | text | First observed working directory |
| `git_branch` | text | First observed branch |
| `git_base` | text | HEAD commit at session start, when known |
| `model` | text | Last model observed, optional |
| `started_at` | date | First event time |
| `ended_at` | date | Last event time; empty while live |
| `status` | select | `live`, `ended`, `incomplete` |
| `event_count` | number | Denormalized on append, for list performance |
| `meta` | json | `{claude_version, tools, cost?, sidechains, cwds?}` |
| `created_at`, `updated_at` | autodate | |

Unique: `(owner, agent, source_session_id)`. Re-importing the same file updates
the same row.

### 4.2 `session_events`

| Field | Type | Notes |
| --- | --- | --- |
| `id` | text | PocketBase id |
| `session` | relation → sessions | Required |
| `seq` | number | Client-assigned, monotonic within the session |
| `kind` | select | See below |
| `actor` | select | `user`, `agent`, `tool`, `system` |
| `at` | date | Source timestamp (fallback: import time) |
| `payload` | json | Bounded and redacted; max ~64 KB |
| `blobs` | json | Array of sha256 ids referenced by the payload |
| `source_key` | text | Stable id for dedupe: `<uuid>#<block>` or `<uuid>#line` |
| `block_index` | number | Index of the content block inside the line |
| `parent_uuid` | text | Claude `parentUuid`, when present |
| `sidechain` | bool | `isSidechain`, or derived for subagents |
| `source_type` | text | Original `type`, for debugging |
| `raw_hash` | text | Hash of the original line, for debugging |

Unique: `(session, seq)` and `(session, source_key)` when set.

`source_key` matters: one transcript line can hold several content blocks
(text + thinking + tool_use), and all of them share the line's `uuid`. Key each
event as `<uuid>#<blockIndex>` (or `<uuid>#line` for line-level events such as
`tool.result`), or the second block of every message is silently dropped as a
duplicate.

Kinds:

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
| `system` | `{text}` (truncated) |
| `comment` | `{text, anchor?}` (later) |
| `review` | `{verdict, findings?}` (later) |

`op` is `write`, `edit`, `delete` or `rename`.

### 4.3 `blobs`

| Field | Type | Notes |
| --- | --- | --- |
| `id` | text | `sha256:<hex>` |
| `project` | relation → projects | Required; scopes access and dedupe |
| `size` | number | Bytes |
| `content` | file | PocketBase file field; compressed text preferred |
| `content_type` | text | `text/plain`, `application/json`, `image/*` |
| `created_at` | autodate | |

Dedup on `(project, id)`, not globally: the same bytes can legitimately appear in
two tenants, and a global id would create a cross-project reference channel. A
blob referenced by no event can be pruned. Cap a single blob at 2 MB; above that
store only `{sha256, size, truncated: true}` and do not upload the file.

---

## 5. Claude transcript mapping

Read the file line by line. For each line:

1. Parse JSON. On failure, record `raw_hash` and skip (never abort a session).
2. Resolve `uuid`, `parentUuid`, `timestamp`, `cwd`, `gitBranch`,
   `isSidechain`, `version`. Skip any line with `isMeta: true`; those are
   injected context, not conversation.
3. Dispatch on `type` and `message.content[]`. Give every emitted event its own
   `seq` and `source_key` (`<uuid>#<blockIndex>`, or `<uuid>#line`).

| Source line | Emit | Notes |
| --- | --- | --- |
| first line of a session | `session.start` | Use the first `cwd`/`gitBranch`. Set `git_base` only for a live session; on import leave it empty and set `meta.imported = true` (HEAD today is not the HEAD at start) |
| `type=user`, `content` text block | `message` (role user) | A line can contain several blocks; emit one event per block with a stable sub-key |
| `type=user`, `toolUseResult` present | `tool.result` | Join to the call by `tool_use_id` when present; otherwise by `parentUuid`/`sourceToolAssistantUUID` |
| `type=user`, `content` `tool_result` block | **skip** if the same line has `toolUseResult` | Avoid duplicates; if there is no `toolUseResult`, emit from the block |
| `type=assistant`, text block | `message` (role assistant) | |
| `type=assistant`, thinking block | `thinking` | Only when thinking capture is enabled |
| `type=user`, image block | `message` with `image_blob` | Store the bytes as a blob when inline; otherwise keep the reference and size. Cap 2 MB |
| `type=assistant`, `tool_use` block | `tool.call` | Input is `block.input`; `wireToolInputs` is redundant and ignored |
| `tool_use` named `Write` | `tool.call` + `file.change` | `op=write`, `after_blob=blob(content)`; `path=file_path`. If the path is gitignored or secret-like, record the path and `redacted: true`, not the content |
| `tool_use` named `Edit` | `tool.call` + `file.change` | `op=edit`, `patch` = unified diff from `old_string` → `new_string`; `after_blob` optional |
| `tool_use` named `NotebookEdit` | `tool.call` + `file.change` | Treat like `Edit` |
| `tool_use` named `Bash` | `tool.call` | The command; file effects are covered by snapshots |
| `type=system` | `system` | Truncate to 2 KB |
| `type=ai-title` / `aiTitle` | session `title` | Do not emit an event |
| `type=tools-used` | session `meta.tools` | Do not emit |
| `type=session-owner` | session `meta` (skip account ids) | Do not emit |
| `type=attachment` | session `meta.environment` (optional) | Working directory, platform, shell |
| `type` in `api-request*`, `queue-operation`, `atis-latch`, `cost-state`, `last-prompt` | skip | Internal and large |

### 5.1 Turns

Claude's transcript does not label turns explicitly. Derive them:

- `turn.start` at the first `message`/`tool.call` after a user `message` that is
  not a tool result. Use `promptId` when present.
- `turn.end` at the last event before the next user prompt.
- `seq` is file order; the turn is a `[start_seq, end_seq]` range stored in
  `meta.turns` on the session, or materialized as events for the UI.

### 5.2 Sidechains and subagents

`isSidechain: true` marks a subagent conversation. Keep the events with
`sidechain=true` and the same `parentUuid` chain. The UI groups them under the
parent turn; do not create a separate session.

### 5.3 Timestamps and ordering

`timestamp` can be missing on internal lines. Fall back to the previous known
time. `seq` is the ordering authority; never sort by `at` alone.

---

## 6. File changes and snapshots

Per-edit events are exact for `Write` and `Edit`. They miss files changed by
`Bash`, generators and formatters. Two mechanisms cover the gap:

**Turn snapshot (primary).** When a turn ends (`turn.end`, or the file becomes
idle for 2 s while watching, or a `Stop` hook fires) **and** a file-touching
tool (`Write`, `Edit`, `NotebookEdit`, `Bash`, or any MCP tool) ran since the
last snapshot. Do not run `git status` on a timer with no file activity; on a
large monorepo that is the difference between invisible and unusable.

1. `git -C <cwd> rev-parse HEAD` for the base.
2. `git status --porcelain=v1` for tracked and untracked paths.
3. For each changed tracked file: `git diff --binary -- <path>` or read the file
   and store its content as a blob.
4. For untracked, non-ignored files: store content as a blob.
5. Emit `snapshot {base_commit, dirty, files[]}`.

Never capture gitignored files. Never read `.env` or common secret paths even if
tracked; record the path and `redacted: true` instead.

**Import-time limitation.** For backfill, the working tree no longer matches the
session. Do not fabricate a snapshot. Mark the session
`meta.snapshot = "missing"` and rely on `Write`/`Edit` events. That is honest and
still useful.

Diff reconstruction:

- Session diff = base commit → last snapshot.
- Turn diff = snapshot N-1 → snapshot N.
- File-level changes from `Write`/`Edit` are rendered from the patch directly.
- If both exist, prefer the snapshot for `Bash`-driven changes and the patch for
  exact edit attribution.

---

## 7. Transport and API

Base: `/api/folio`, existing auth. Every endpoint checks project membership.

### 7.1 Create or upsert a session

```
POST /api/folio/sessions
{
  "project": "<ref or id>",
  "agent": "claude-code",
  "source_session_id": "976e6844-...",
  "title": "...",
  "cwd": "/Users/.../repo",
  "git_branch": "feat/x",
  "git_base": "a1b2c3d",
  "started_at": "2026-11-30T16:00:00Z",
  "meta": { "claude_version": "2.1.322" }
}
→ 200 { "id": "...", "created": true }
```

Idempotent on `(owner, agent, source_session_id)`. A second import returns the
same id with `created: false`.

### 7.2 Upload a blob

Binary and large text does not travel inside an event payload. Upload it first,
then reference the hash:

```
POST /api/folio/sessions/{id}/blobs
Content-Type: multipart/form-data

file: <gzip or raw bytes>
sha256: <hex>            # verified server-side
content_type: text/plain
→ 200 { "id": "sha256:<hex>", "size": 1234, "existed": false }
```

Rules:

- The server recomputes the hash and rejects a mismatch (`400`).
- Dedupe on `(project, sha256)`; a repeat returns `existed: true` with the same id.
- Cap at 2 MB compressed. Above that, do not upload: emit the hash, size and
  `truncated: true` in the event instead.
- Blobs belong to the session's project, so a reference cannot cross tenants.
- Upload blobs before the batch that references them. A batch naming a missing
  blob is accepted but the UI shows "content unavailable".

### 7.3 Append events

```
POST /api/folio/sessions/{id}/events
{
  "events": [
    {
      "seq": 1,
      "kind": "message",
      "actor": "user",
      "at": "...",
      "payload": { "role": "user", "text": "..." },
      "source_key": "<uuid>#0",
      "block_index": 0,
      "parent_uuid": null,
      "sidechain": false,
      "source_type": "user",
      "raw_hash": "sha256:..."
    }
  ]
}
→ 200 { "accepted": 1, "duplicates": 0, "highest_seq": 1 }
```

Rules:

- Batch up to 200 events or 1 MB, whichever comes first.
- Dedupe on `(session, seq)` and `(session, source_key)`.
- On a partial conflict, accept what is new and return counts; never 409 the
  whole batch.
- Validate `kind`, cap `payload` at 64 KB, cap `raw_hash`/ids at 128 chars. A
  patch or output above the cap moves to a blob; the event keeps the hash.
- Update `sessions.ended_at`, `status` and `event_count` in the same request.
- Reject if the caller is not a project member (`404`, matching the rest of the
  API's tenancy behavior). Writing a session requires `editor` or `owner`;
  viewers can read only.
- Accept gaps in `seq`. A partial import is normal. The UI orders by `seq` and
  shows a small warning when the sequence is not contiguous.

### 7.4 Read

```
GET /api/folio/sessions?project={ref}&status=live,ended&agent=&limit=&offset=
GET /api/folio/sessions/{id}
GET /api/folio/sessions/{id}/events?after_seq=&kind=&limit=
PATCH /api/folio/sessions/{id}         { ticket, title, status }
POST /api/folio/sessions/{id}/attach   { ticket }
POST /api/folio/sessions/{id}/summarize  → creates a log/handoff entry (phase 2)
POST /api/folio/sessions/{id}/shares    { label } → { token }
```

`GET /sessions/{id}` returns the session plus the first 200 events, the last
snapshot, and blob URLs. The UI pages the rest with `after_seq`.

Sharing reuses `GET /api/share/{token}` with `kind: "session"`: the public view
returns the session, a bounded event list (messages, tool calls, file changes),
and read-only blob URLs. Strip user ids and local absolute paths.

### 7.5 Realtime

Add `sessions` and `session_events` to the live adapters in
`packages/folio-ui/src/app/container.tsx`. Subscribe with
`filter: session = "<id>"` and append events by `seq`; buffer out-of-order
inserts for ~500 ms before rendering. A "live" session is one whose last event is
under 60 s old; no presence protocol in R1.

---

## 8. CLI and local storage

### 8.1 Commands

```
folio capture import [path] [--since 30d] [--project <ref>] [--dry-run]
                            [--with-thinking] [--force]
folio capture watch [--project <ref>] [--interval 1s] [--once]
folio capture status
folio capture install [--agent claude] [--hooks] [--daemon]   # hooks: phase 2
folio capture prune [--before 90d]

folio session list [--project <ref>] [--live]
folio session show <id-or-source-id>
folio session attach <id> <ticket>
folio session share <id> [--label "..."]
folio session summarize <id> [--handoff]
```

- `import` scans `~/.claude/projects` by default, or a given path/file. It
  confirms the directory once and stores the consent in the config. On import,
  `started_at` is the first event time, `ended_at` the last, and `status` is
  `ended`; no `session.end` line is invented. A file still growing is imported
  as `live` unless `--once` is explicit.
- `watch` discovers new files and tails them. Polling is acceptable; a
  filesystem watcher is optional.
- `install` writes the Claude plugin hooks (phase 2) and, if requested, a
  launchd/systemd user service for `watch`.

### 8.2 Local spool

SQLite at `$FOLIO_CONFIG_DIR/capture.db`. The config dir is the same one the
bindings use (`projects.json`): `os.UserConfigDir()/folio`, which is
`~/Library/Application Support/folio` on macOS and `~/.config/folio` on Linux:

```sql
sessions(id, project_ref, agent, source_session_id, cwd, git_branch,
         git_base, started_at, ended_at, status, title, meta, remote_id)
events(id, session_key, seq, kind, actor, at, payload, blobs,
       source_key, block_index, parent_uuid, sidechain, source_type, raw_hash,
       synced INTEGER DEFAULT 0)
sync_state(session_key PRIMARY KEY, highest_seq, updated_at)
raw(session_key PRIMARY KEY, path, imported_at, gzip)
```

The spool is the durability layer. `import`/`watch` write here first, then sync.
An interrupted or offline run resumes from `synced`.

### 8.3 Raw archive

Keep the original JSONL, gzipped, under `$FOLIO_CONFIG_DIR/capture/raw/`. It is
local only in R1. It lets a parser fix re-derive events without asking the user
to reinstall. Document it and let `capture prune` remove it.

---

## 9. Mapping sessions to projects and tickets

Resolution order (reuse `config.Project` and `config.Bind`):

1. `--project` flag.
2. `FOLIO_PROJECT`.
3. The directory binding for `cwd`.
4. If the repo has a folio project match by name, offer it; do not guess.

Ticket resolution:

1. `FOLIO_TICKET` or `--ticket`.
2. The branch name matched against ticket slugs (`feat/<slug>`, `<slug>/...`).
3. If exactly one `in_progress` ticket exists in the project, use it.
4. Otherwise leave the session unattached. The UI offers "attach to ticket".
   Never create a ticket automatically in R1.

At session end (phase 2), derive one readable record:

- `log` entry attached to the ticket, body = a short summary + link to the
  session, `meta = {source: "capture", session_id, agent}`;
- or a `handoff` if `folio session summarize --handoff`, with `meta.outcome` set
  to `succeeded` or `failed`.

Raw events stay; the derived record is what the UI and the next agent read.

---

## 10. Privacy and retention

Defaults:

- Thinking: **off** by default; `--with-thinking` opts in. Accept
  `--no-thinking` as a no-op alias so a documented command does not surprise.
- Tool outputs: truncated to 8 KB in the event. The full output becomes a blob
  only when it is under 64 KB; above that, record the hash, size and
  `truncated: true`.
- Files: never gitignored files; never `.env`, `*.pem`, `*.key`, `id_rsa*`,
  `.npmrc`, `.netrc`; redact obvious token patterns.
- Absolute paths: keep locally; strip the user's home prefix in shared views.
- Raw archive: local only; `capture prune --before 90d`.
- Server events: default retention 90 days, configurable per project in a later
  phase. Derived logs/handoffs are permanent.
- Per-project capture policy: `off`, `metadata` (counts only), `full`.

Consent: `import`/`watch` print exactly which directories are read, what is
stored locally, and what is sent. `FOLIO_CAPTURE=0` disables capture.

Untrusted input: transcripts contain text the agent read from the web or a repo.
Never render captured text as HTML; markdown rendering already escapes; keep
tool output in code blocks.

---

## 11. Hooks (phase 2, after import works)

Add a folio Claude Code plugin using the pattern already proven in
`apps/verify/plugin/hooks`:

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

- The hook reads stdin, appends to the spool, tries one short sync, exits 0.
- Hard 2 s timeout; silent on failure; `FOLIO_CAPTURE=0` disables.
- `session-start` may also print the compact resume as additional context. Do
  not do this in R1; keep capture and context injection separate features.
- `post-tool` covers every tool, not only file edits: Bash and MCP calls are
  answers to "what did the agent do". Filter in the hook, not in the matcher.
- `stop` triggers a snapshot and a sync, and records the handoff outcome:
  `succeeded` when the turn ended normally, `failed` when it errored. `failed`
  means only "could not finish"; bad results on finished work are still
  `succeeded`. It must not block the turn.
- Hooks must be safe when the transcript is also being watched: dedupe by
  `source_key`, then by `seq`.

The watcher stays as the fallback for agents without hooks and for backfill.

---

## 12. Provider abstraction

Put the parser behind one interface so Codex is an adapter, not a rewrite:

```go
// apps/cli/internal/capture
type Source interface {
    Name() string                                   // "claude-code"
    Discover(roots []string) ([]SessionRef, error)
    Parse(ref SessionRef, opts ParseOptions) ([]Event, error)
    Tail(ref SessionRef, from time.Time) (<-chan Event, error)
}
```

- `claude.go`: the JSONL mapping in section 5.
- `codex.go`: discover the Codex session log directory and map its records; the
  schema is different but the normalized events are the same.
- `generic.go`: a JSONL adapter for agents that emit `{role, content}` or
  `{tool, input, output}`; useful for Pi and custom harnesses.

Session discovery should be explicit about roots (`~/.claude/projects`,
`~/.codex/...`) and must not scan the home directory broadly.

---

## 13. UI

Route: `/$client/$domain/$slug/sessions` and `/sessions/$id` (add to the sidebar
after Tickets).

List row: title, agent badge, ticket, branch, started, duration, event count,
live dot.

Session page, two panes:

- **Left: timeline.** Messages, collapsible tool calls (name + first line of
  input), tool results (truncated, expandable), file-change chips, sidechain
  groups. A turn header shows the prompt and the turn diff stat.
- **Right: changes.** Turn selector (All / Turn N), file list with seen state,
  diff viewer. When a snapshot is missing, say "changes were reconstructed from
  edits" rather than showing a false diff.
- **Header actions:** attach to ticket, share, copy link, open related ticket,
  summarize into log/handoff (phase 2).
- **Live:** subscribe to events; append at the bottom; show a "N new" pill when
  scrolled up.

Rendering rules: cap the timeline at ~2,000 events with a "load earlier" button;
keep long outputs collapsed; never auto-expand thinking.

---

## 14. Two-week R1 plan

Assumes one focused engineer.

### Week 1 — capture and storage

| Day | Deliverable |
| --- | --- |
| 1 | `domain/session.go`, `ports` additions, `services/session_service.go` with membership checks and dedupe |
| 2 | PB collections `sessions`, `session_events`, `blobs` + indexes; admin browse; access rules mirroring issues |
| 3 | HTTP: create/upsert, append batch, read, attach; handler tests including duplicates and tenancy |
| 4 | `apps/cli/internal/capture/claude.go` parser + fixtures for Write/Edit/Bash/results/sidechain/duplicate tool results; add multipart blob upload to `apps/cli/internal/client` |
| 5 | `capture import`: discover, parse, spool, sync, retry, `--dry-run`; import the real 35 sessions |

### Week 2 — watch, UI, share

| Day | Deliverable |
| --- | --- |
| 6 | `capture watch` (discovery + tail + idle snapshot), `capture status`, `capture prune` |
| 7 | Session list and detail routes, timeline + changes panes, realtime subscription |
| 8 | Project/ticket mapping, `session attach`, raw archive and consent output |
| 9 | Share link for a session; redaction and path stripping; page tests |
| 10 | Demo pass on real sessions, retention defaults, docs, and the phase-2 hooks stub |

### Acceptance

- [ ] `folio capture import` ingests the 35 existing sessions in under 60 s, and a
      second run adds zero duplicates.
- [ ] A new session started with `folio capture watch` appears in the UI within
      3 s of a new line being written.
- [ ] A `Write` shows the exact content, an `Edit` shows a patch, and a `Bash`
      change appears in the turn snapshot.
- [ ] A session with 1,000 events renders without freezing and pages events.
- [ ] Attaching a session to a ticket is one action and survives reload.
- [ ] A share link renders the session logged out, with home paths stripped and
      no thinking captured.
- [ ] Killing the network mid-import and resuming produces no duplicates and no
      gaps.
- [ ] `FOLIO_CAPTURE=0` leaves no trace and does not slow the agent when
      watching or hooked.

---

## 15. Non-goals for R1

- Live co-editing, presence, shared drafts, or joining a running session.
- A replicated database or CRDT. Git snapshots plus ordered events are the model.
- Capturing files outside the project or gitignored files.
- Model calls during capture. Summaries are phase 2 and opt-in.
- Codex support. The interface exists; the adapter comes after Claude is solid.
- Editing a session. Sessions are immutable; comments and reviews are separate
  records added later.

---

## 16. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Claude changes the JSONL schema | Whitelist fields, keep raw lines, skip unknown types, version the parser, test against a fixture set |
| Duplicate tool results (block + `toolUseResult`) | Dedupe rule in section 5; fixtures cover it |
| Huge tool outputs | Truncate at ingest, blob only under a cap, hash above it |
| Secrets in transcripts | Redaction, excluded paths, thinking off by default, local raw archive only |
| PB single-writer saturation | Batch inserts, small rows, prune; move events to Postgres if a team exceeds SQLite |
| Import maps to the wrong project | Use `cwd` + binding; show the mapping in `--dry-run`; never guess on ambiguity |
| Users feel spied on | Explicit consent output, per-project policy, `FOLIO_CAPTURE=0`, local-first archive |
| Scope creep into live collaboration | R1 stops at capture/replay/share; cold join is R2 and live is explicitly out |

---

## 17. Where this lands in the roadmap

This spec replaces phase 1 of the earlier plan (hooks first) with a cheaper
sequence:

1. **R1 (this spec):** transcript import/watch, events, session UI, share.
2. **R2:** hooks for latency and context injection; derived log/handoff at
   session end; `folio join` for a cold handoff into a worktree.
3. **R3:** review from captured turns; Codex adapter; retention policy UI.
4. **R4:** live collaboration, only if the data proves people want it.

The earlier product doc's conclusion still holds: capture is table stakes, not
the moat. The moat remains the decision and evidence layer on top of it — and
this spec is what gives that layer something real to sit on.
