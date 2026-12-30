# folio for Claude Code and Codex

**Value, latent issues, and proposed solutions for the local Rust CLI**

Status: proposal · Companion: [UI redesign brief](../ui/redesign-brief.md) · Capture spec: [automatic-capture](automatic-capture.md)

**Implementation status (checked 2026-12-28).** Done: `init --agent`,
`init --hooks`, `note` (doc, log, journal inference), entry provenance
(`source`, `agent`, `session`, `cwd`), ticket history, local claims,
`worklog write`, `review import`, `stats` and `doctor` (counts only).
Each open gap below has a **Status** line and a child ticket under
`product-gaps-agent-loop` in the `folio` project.

---

## 1. Verdict

folio has real value for developers using Claude Code or Codex, but not the
value the old surface suggested. It is not "memory for an agent". Agents already
have project files, session resume and compaction. It is **agent-agnostic,
human-reviewable project memory with evidence**: a ticket that carries its own
handoff, decision record, verification run and review findings, readable by a
human and by the next agent — whichever agent that is.

The backend is now a Rust CLI over local Markdown files. There is no PocketBase,
no HTTP API, no account, no web UI and no server. Git is the sync and sharing
mechanism. Capture, agent onboarding, `note` and provenance now exist in a
first form. Hooks, ticket history, local claims, verify worklogs and review
finding import also exist. The remaining gaps are cross-machine coordination,
the review controller and the desktop surface.

Two sentences still decide the roadmap:

> If the agent forgets `folio resume` and `folio handoff write`, the dataset
> rots — which is the failure the product exists to prevent.

> If a solo developer on one repo with one agent cannot feel the benefit in the
> first hour, they will not keep a second brain for the agent.

So the next work is not more record types. It is **closing the loop** (automatic
context in, automatic capture out), **removing setup friction** (one command,
AGENTS.md), and **proving the benefit** (instrumentation and a
benchmark).

---

## 2. The value that is real

### 2.1 Jobs where folio beats the native stack

| Job | Native Claude Code / Codex | folio | Verdict |
| --- | --- | --- | --- |
| Remember project rules | `CLAUDE.md`, `AGENTS.md` | Docs, journal, knowledge | Native is faster and better for the first hour |
| Resume yesterday's session | `/resume`, `--continue`, compaction summary | Curated handoff with state, next step, traps, branch/PR and a drift warning | folio wins when the next session is days later, or a different agent |
| Decompose multi-week ambiguous work | Plan mode, todo lists | Tickets, child trees, blockers, plans | folio wins on structure; heavier for small work |
| Record a decision | Chat scrollback | ADR with context, options, pros/cons, rationale, versions; an interview that grills you first | folio wins clearly |
| Prove the work | Run the commands yourself | Verify/review evidence written to the ticket | Planned; strongest when integrated |
| Share with a teammate or client | Session links, repo access | A Git repository of readable Markdown | Works through Git; no hosted share links |
| Continue in a different agent | Each agent's memory is its own; no shared, structured record | One workspace any agent that can run a shell can read and write | The strongest differentiator against native features |

### 2.2 The one thing mainstream agents do not ship

A work item that carries its own:

1. **handoff** written for the next session (not a lossy compaction summary),
2. **decision** with the alternatives that were rejected and why,
3. **verification evidence** (measured checks, not model claims),
4. **independent review findings** and a human decision,
5. **history** that survives the agent, the model and the tool.

Claude Code and Codex are single-player and single-vendor. folio is
multi-agent, Git-portable and human-curated. That is the product.

### 2.3 Who it is for, and who it is not for

**Strong fit**

- A team (2+) where several sessions and agents touch the same repository.
- Long-lived projects where decisions must outlive the chat.
- Agencies: client/domain grouping and readable project files are a real fit.
- Anyone who uses more than one agent and wants one record.
- Work that needs an audit trail: regulated codebases, client work, handovers.

**Weak fit (today)**

- A solo developer, one agent, one repo, short tasks. The native stack plus a
  notes file covers most of it with none of the setup.
- A team unwilling to use Git for access control and sync.
- Work where the agent never writes anything down, because then there is no
  automatic trace at all.

The local CLI removes the account/server barrier. It does not remove the habit
barrier; that is what capture and hooks are for.

---

## 3. The six latent issues

These are product-design gaps, not bugs. Each one caps adoption.

| # | Issue | Symptom | Evidence in the Rust backend | Cost |
| --- | --- | --- | --- | --- |
| 1 | **Pull, not push** | Nothing reaches the agent unless it remembers to ask | `folio skills` and `capture import/watch` exist, but no session-start hook or automatic context | The dataset goes stale silently |
| 2 | **Session-end friction** | Handoffs get skipped exactly when context is thinnest | `folio handoff write` requires prose and an outcome; no draft-first path | The highest-value record is the one least likely to exist |
| 3 | **Setup cost and reach** | Few finish wiring the agent | `folio init --agent` writes a CLAUDE.md/AGENTS.md block; MCP is out of scope for this version | Adoption ceiling before value is reached |
| 4 | **Concept sprawl** | Agents pick the wrong record kind | `folio note` infers log/doc/journal and stamps provenance; the explicit commands remain | Noisy data and a confusing UI |
| 5 | **No provenance** | "What did the agent do?" cannot be answered | `note` and the entry commands stamp `source`, `agent`, `session` and `cwd` in `Entry.meta`; ticket history is append-only | The audit trail is weaker than it looks |
| 6 | **No evidence it works** | Adoption rests on belief | No instrumentation, no benchmark, no published numbers | No reason to switch, no way to improve |

A seventh, smaller issue: **no coordination between agents**. The local
workspace lock serializes writers on one machine, and `--expect-updated-at`
catches stale ticket updates, but two machines syncing through Git can still
conflict. It matters as soon as capture makes concurrent sessions common.

---

## 4. Proposed solutions

Each proposal states what to build, the mechanics, effort (**S** ≈ 1 day,
**M** ≈ 3–5 days, **L** ≈ 1–2 weeks), acceptance and risk. Ordered by leverage.

### 4.1 Automatic session boundaries (hooks)

**The issue.** The value depends on a habit: call `resume` at the start,
`handoff write` at the end. Agents forget, especially at the end of a long
session.

**Status (2026-12-29).** `folio hook session-start|stop|pre-compact` exists,
`folio capture hook` is an alias for it, `FOLIO_HOOKS=0` disables it, and
session-start prints the compact ticket context. `folio session start|end` keeps
a marker per checkout in `.folio/sessions.json`, and the hook reads it. The hook prints a one-line hint when no ticket
resolves, and the pre-compact hook writes a checkpoint log, skipping one that
repeats the last.

**Proposal.** Treat session boundaries as the integration point, not the CLI
invocation. Add a `folio hook` family and ship it in the Claude Code plugin. The
commands are also callable by hand, so nothing is Claude-specific at the core.

```
folio hook session-start    # SessionStart
folio hook pre-compact      # PreCompact
folio hook stop             # Stop
folio session start|end     # manual equivalents
```

**Mechanics.**

1. `folio session start [--ticket <slug|id>]` resolves, in order: explicit
   ticket, `FOLIO_TICKET`, the active session marker for the workspace, a branch
   match, or the single `in_progress` ticket. If several candidates remain, print
   them and do not guess. Write the marker in `.folio/`, never in the Markdown
   records, and print the compact resume.
2. `folio hook session-start` reads the host payload on stdin, calls the resolver
   in-process, prints the host's additional-context JSON. With no ticket, print
   one line: `folio: no ticket bound — run folio session start`.
3. `folio hook pre-compact` appends a checkpoint log — last verified change, open
   questions, files touched — so a compaction cannot erase the session's work
   from the record.
4. `folio hook stop` writes a draft handoff with an outcome (4.2) and exits 0. It
   never blocks the turn.
5. Hooks are defensive: `FOLIO_HOOKS=0` disables everything; a hard 2-second
   timeout; a fast-fail path (≤500 ms) when the workspace is unreadable; silent
   failure (debug text only with `FOLIO_DEBUG=1`).

Plugin configuration:

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "folio hook session-start" }] }],
    "PreCompact":   [{ "hooks": [{ "type": "command", "command": "folio hook pre-compact" }] }],
    "Stop":         [{ "hooks": [{ "type": "command", "command": "folio hook stop" }] }]
  }
}
```

**Codex.** Add the same commands to an `AGENTS.md` block written by
`folio init --agent codex`, plus the instruction to call `folio session start`
before the first action and `folio session end` before finishing. If Codex
exposes lifecycle hooks later, the same commands plug in.

**Effort.** M. The resolver and compact renderer are the bulk; wrappers are
small.

**Acceptance.**

- A bound ticket receives the resume in context with zero tool calls, in under
  2 seconds.
- With no ticket bound, the session is unaffected and shows one hint line.
- With folio unreadable, the session starts normally within 500 ms.
- A session that ends via the host produces a draft handoff without typing.
- `FOLIO_HOOKS=0` removes every hook effect.

**Risk.** Hook APIs change. Keep the hook commands as the stable interface, pin
the plugin version and test against the installed host. Transcript formats are
host-private; never make them the only path.

---

### 4.2 Draft-first capture (`stop`)

**The issue.** Asking for a three-part prose briefing and an outcome at the end
of a session is the worst possible moment to ask for writing.

**Status (2026-12-29).** `folio stop` builds a draft with `--draft`, `--auto`
and `--yes`, and reads a transcript with `--from`. `--auto` marks the entry
`draft = true` and updates it on a second run of the same session. The stop hook
writes that draft. Not done: `failed` for a turn that errored, `--summarize` (the CLI has no model layer), the
`## Evidence` section in the draft, and the plan next step. Traps counts the
failing checks of the latest verify run. `resume` labels a draft and shows the last written handoff beside it.

**Proposal.** Make the handoff **draft-first**: build a draft from local evidence
already in the workspace, then let the agent or human edit it.

```
folio stop <ticket> --outcome <succeeded|failed> [--draft|--auto] \
           [--from <transcript>] [--summarize] [--yes]
folio stop <ticket> --outcome succeeded - <<'BODY'   # the explicit path stays
BODY
```

**Outcome.** `--outcome` is required. `failed` means the session could not
finish its step; finished work with bad results is still `succeeded`. The value
goes in the handoff `meta`, and `resume` prints it. A host hook that writes the
draft supplies `succeeded` for a normal turn end and `failed` only when the
turn errored.

**Mechanics.**

1. **Deterministic draft, no model.** Compose Markdown:
   - `## State` — branch, HEAD, commits since the previous handoff, changed
     files (top 10 by churn), last assistant message when a transcript exists;
   - `## Next` — open children titles, plan next step, `next:` from the previous
     handoff;
   - `## Traps` — failing checks from the latest verify run, uncommitted paths,
     drift between the handed-off checkout and the current one;
   - `## Evidence` — latest verify run id and pass/fail counts.
2. **Optional summary.** `--summarize` uses whatever local model layer exists,
   with a fixed prompt and a budget, to turn the draft into three paragraphs. Off
   by default; the evidence path needs no model or network.
3. **Dirty trees.** `--auto` records `dirty: true` and the paths in the entry
   `meta` instead of refusing. `--allow-dirty` keeps explicit behavior.
4. **Draft marker.** `meta = {"draft": true, "source": "hook"}`. `resume` labels
   it "draft handoff". A human edit or `--yes` clears it.
5. **Idempotency.** A session-end hook that runs twice updates the same draft
   (keyed by session id) rather than writing two handoffs.

**Effort.** S–M. The draft renderer is the work; `--summarize` is wiring.

**Acceptance.**

- A session closes with zero typing and produces a handoff naming the outcome,
  the branch, the changed files and the open children.
- The next `resume` shows it labelled draft; a human can edit it.
- No transcript content leaves the machine unless `--summarize` is explicit.
- A dirty tree never blocks an automatic stop; dirty paths are visible.

**Risk.** A draft that looks authoritative but is wrong is worse than none.
Label it, keep deterministic evidence separate from the model summary, and never
store raw transcripts outside local capture archives.

---

### 4.3 One-command onboarding

**The issue.** Wiring an agent still takes several steps: initialize the
workspace, teach the agent the commands, maybe install a plugin. A Codex user
has no documented path.

**Status.** `folio init --agent claude|codex|both` is implemented and writes an
idempotent agent block. `session summarize` produces a deterministic log or
handoff, `capture watch` records Git snapshots, and `capture hook stop` imports
on the host's Stop hook. `init --hooks` installs SessionStart, Stop and
PreCompact hooks; SessionStart prints compact ticket context. Write content is
stored as blobs, snapshots are turn-linked and idempotent, and live sessions
reconcile to ended after 60 seconds. MCP is explicitly **out of scope for this version**; the CLI
and the agent instruction block are the only interfaces. `init --project` wires a code repository, `--git` adds
a `post-commit` hook that records agent commits, and `--force` replaces a hook
folio did not write. `doctor` reports the project binding,
the folio blocks, the installed hooks and the last written handoff of the current
folder. Not done (2026-12-30): a plugin version (there is no folio plugin) and
the last resume age (`resume` records nothing).

**Proposal.** One idempotent command that wires the agent environment.

```
folio init [--project <ref>] [--agent claude|codex|both]
           [--git] [--force]
```

**`folio init` steps** (each skippable and idempotent):

1. Resolve or create the workspace and project; no login and no account.
2. Write an agent block between markers, never touching the rest of the file:

   ```md
   <!-- folio:start -->
   ## folio
   Before your first action: `folio resume PROJECT TICKET`.
   Before you finish: `folio handoff write ...`.
   Read the full guide with `folio skills`.
   <!-- folio:end -->
   ```

   into `CLAUDE.md`, `AGENTS.md`, or both.
3. Optionally install Git hooks that attach commits to the active session.
4. Print what changed, what was already correct, and the exact next command.

**Codex.** The same `AGENTS.md` block is the integration path. No separate
server or protocol is required.

**Acceptance.**

- On a fresh machine, `folio init` plus the agent block lets the agent read a
  ticket and write a note through the shell.
- A Codex session can do the same through `AGENTS.md`.
- Running `folio init` twice changes nothing but the report.
- `folio doctor` verifies workspace, binding, plugin/hook install and agent
  block presence in one screen.

**Risk.** Agent instruction files drift between tools. Keep one generated block,
mark it clearly and never overwrite surrounding text. A protocol adapter can be
reconsidered later; it is not part of this version.

---

### 4.4 Agent-facing verbs, typed records underneath

**The issue.** An agent writing a note must choose among `doc`, `journal`, `log`,
`handoff` and `resolution` commands. It will choose wrong, and the dataset gets
noisy.

**Status.** `folio note` is implemented with inference and provenance. Rule 2
is `--resolve`, which closes the ticket. Rule 3 is `--outcome`, which writes a
handoff; there is no `--session-end`.

**Proposal.** One write verb for agents, inference for the kind, typed records
underneath.

```
folio note "<markdown>" --ticket TICKET [--kind auto|log|journal|doc|handoff]
folio note --file - --ticket TICKET
folio note "<markdown>" --project PROJECT
folio entry update ENTRY [--body -]
```

Inference rules, in order:

1. `--kind` wins.
2. Closing with an answer (`ticket resolve`) → `resolution`.
3. Session end (`--session-end` or `session end`) → `handoff`.
4. Explicit `--doc` or `--title` on a long-lived page → `doc`.
5. Attached to a ticket or plan with no title → `log`.
6. Otherwise → `journal`.

Keep explicit commands so nothing breaks; `note` is the one the agent guide
teaches. Put the decision table in `folio skills`:

| You want to… | Run |
| --- | --- |
| Record what happened | `folio note "…" --ticket TICKET` |
| End the session | `folio session end` |
| Write a page to keep | `folio doc create "Title" ...` |
| Close a decision ticket | `folio ticket resolve ...` |
| Record something project-wide | `folio note "…" --project` |

**Effort.** S–M.

**Acceptance.** Given only `folio skills`, an agent picks the intended verb in a
scripted evaluation of 20 scenarios at least 18 times. `AGENTS.md` names only
`note` and `session end`, not the five kinds.

**Risk.** Inference can be wrong; make it visible in output ("wrote a log") and
allow editing.

---

### 4.5 Provenance and status events

**The issue.** Every write has a `created_by` string, but not the source, agent
or session. The product cannot answer "what did the agent do", and there is no
real ticket timeline.

**Proposal, phase A — provenance with no migration.** `Entry.meta` is a
`BTreeMap<String, String>` in the Markdown frontmatter. Use it now.

Every write stamps:

```json
{
  "source": "cli|hook|capture",
  "agent": "claude-code|codex|unknown",
  "model": "optional",
  "session": "host session id or local ULID",
  "cwd": "/abs/path",
  "draft": true
}
```

The CLI detects the host from the environment (`CLAUDECODE`, Codex variables)
and accepts `--agent`/`FOLIO_AGENT` overrides. There is no server to stamp a
source header, so the CLI is the source of truth and the values are labelled as
claims.

Use it immediately for:

- capture-derived logs and handoffs;
- draft versus curated handoffs;
- verify logs: `{"source":"folio-verify","run_id":…,"checks":{"pass":n,"fail":n}}`;
- review findings published as tickets;
- a future filter: "by Claude Code", "by me".

**Status.** Phase A provenance is stamped by `note` and the entry commands.
`model` is `FOLIO_MODEL`, or the model of the captured session. It is absent
until the session is first captured.
Phase B is implemented as an append-only `tickets/<ticket-id>/events.ndjson`
with `folio ticket history`.

**Proposal, phase B — ticket events.** Add one append-only per-ticket event log,
for example `tickets/<ticket-id>/events.ndjson` beside the ticket file:

```json
{
  "kind": "status|note|assignee|parent|link|archive|claim",
  "from": "open",
  "to": "in_progress",
  "actor": "…",
  "source": "cli",
  "agent": "claude-code",
  "at": "…",
  "meta": {}
}
```

Write it in the application service in the same call as the mutation, expose it
through `folio ticket history`, and use it for the ticket timeline and project
activity. Backfill nothing; label "history begins <date>". The UI brief needs
this to stop fabricating child-closed events from `updated_at`.

**Effort.** A: S. B: M, because it touches every ticket mutation, the adapter and
the CLI.

**Acceptance.**

- For any new event, the ticket timeline answers who changed what, when, from
  what, through which agent.
- No pre-migration event is invented.
- The UI can distinguish an agent draft from a human-edited handoff.

**Risk.** Direct Markdown edits bypass the services. Note the gap rather than
pretending the trail is complete. Events duplicate data; keep them small.

---

### 4.6 Claims and concurrency

**The issue.** Two agents can work the same ticket and overwrite each other's
note, handoff or status. Capture makes this more likely.

**Current state.** A workspace lock serializes CLI writers on one machine.
`ticket update --expect-updated-at` rejects a stale write. Git merges conflicts on
sync.

**Status.** Local advisory claims are implemented with `folio claim`,
`release` and `claims`; they are stored in `.folio/claims.json`, recorded in
ticket history, and are explicitly not cross-machine leases. Optimistic
`--expect-updated-at` remains the write-conflict guard.

**Proposal.** Do not build a distributed lock. Keep optimistic concurrency and
make conflicts visible. Add advisory claims only if multi-machine work proves
they are needed:

```
folio claim TICKET --ttl 30m [--session ID]
folio release TICKET
folio claims [--project PROJECT]
```

- A claim is `{ticket, actor, session, until}` stored locally, not in the ticket
  file.
- A second live claim is refused unless `--force`.
- Expired claims are ignored.
- Cross-machine claims are advisory at best; Git is not a lease service. Say so
  in the UI and command output.

**Effort.** M, mostly design and tests.

**Acceptance.**

- Two local sessions on one ticket get a clear stale-write conflict instead of a
  silent overwrite.
- A crashed session's claim expires.
- `--force` is the only takeover and is recorded in ticket events once they
  exist.

**Risk.** Leases deadlock well-meaning users. Keep TTLs short, show the holder,
make `--force` one flag away, and do not pretend Git gives strong coordination.

---

### 4.7 Close the quality loop (verify + review)

**The issue.** The best evidence in the product is not wired into the work.

**Status (2026-12-29).** Items 1 and 2 are done: a verify log keeps `run_id` and
the pass and fail counts in its `meta`. Not done: the latest-run summary and
ticket badge. The completion gate (3) is done: `project update
--require-verify` opts in, and only written handoffs count, not drafts. The
`## Evidence` section in `resume --compact` (4) is done.

**Proposal.** Make evidence a first-class part of the ticket.

1. **Verify evidence.** `folio worklog write` is implemented for compatibility
   with `folio-verify --ticket`/`--plan`; the run report becomes a log and
   `resume` shows it. Structured `meta`, a latest-run summary and a ticket badge
   remain.
2. **Review findings.** `folio review import` reads
   `folio-review findings REVIEW --format json` and creates one child ticket per
   open finding under the reviewed ticket, with severity, location, author and
   review tags. Fixed/dismissed/obsolete findings are skipped; duplicate titles
   are not recreated. The human decision is still recorded separately.
3. **Completion gate (opt-in).** `ticket update --status done` refuses when the
   project opts in and there is no passing verify run after the last handoff.
   `--force` records why.
4. **Resume includes evidence.** The compact resume lists the latest run and open
   review findings under `## Evidence`.

This is the most defensible loop: a ticket is done when it is verified, reviewed
and decided, not when the agent says so.

**Effort.** S for evidence meta; M for publish-in; S for the gate.

**Acceptance.** A closed decision ticket shows its answer, verify evidence and
review decision in one place; a confirmed finding appears as a child ticket with
a link back.

**Risk.** Review records are local until a publish format exists. Start with a
link and evidence, not a full sync.

---

### 4.8 Prove it: instrumentation and a benchmark

**Status.** `folio stats` and `folio doctor` now expose local workspace, capture
and sync counts. `stats --since` reports sessions ending with a written or draft
handoff, stale tickets and median time to first log. With `FOLIO_USAGE=1`,
resumes, estimated compact resume tokens and claim conflicts are recorded in
`.folio/usage.ndjson`, which is never synced.
The benchmark ran on 2026-12-30 and missed the token target. See
[the results](benchmark-2026-12-30.md). Handoffs and repeated questions are not measured.

**Proposal.** Instrument the loop locally, then run a small honest benchmark.

**Instrumentation.**

- `folio stats --since 30d`: resumes per day, sessions ending with a handoff
  (auto vs manual), stale tickets (no log in 14 days), median time from start to
  first log, tokens returned by `resume --compact`, claim conflicts.
- `folio doctor`: workspace, project binding, plugin version, hook install,
  agent block presence, last resume age, last handoff age.
- Optional local event file; no telemetry by default.

**Benchmark design.**

- 6 tasks on 2 repositories, 2 conditions (native vs native + folio),
  counterbalanced.
- Measures: tokens to restore context, time to first correct action, repeated
  questions, sessions ending with a handoff, review findings and rework.
- Success thresholds: **50% fewer tokens to restore context**, **≥80% of sessions
  ending with a handoff**, **<10% repeated questions**.
- Publish protocol and raw numbers. If the numbers are bad, say so.

**Effort.** S–M.

**Risk.** Agent benchmarks are noisy. Use the same model, temperature and task;
report variance; prefer a within-subject design.

---

## 5. Sequencing

Ship in this order. Each phase is usable on its own; phase 1 is the gate.

| Phase | Ships | Why now | Effort |
| --- | --- | --- | --- |
| **0. Measure** | Entry `meta` stamping, `folio stats`, `folio doctor`, baseline | Know the start before changing behavior | S |
| **1. Close the loop** | `session start/end`, `hook *`, draft-first `stop`, Claude plugin hooks | Removes "remember to use it" | M |
| **2. Reach** | `init --agent`, `AGENTS.md` + Codex, `skills` | Turns install into a command; agent-agnostic | M |
| **3. Simplify** | `note` with inference, `resume --compact` budget | Fewer wrong writes; agent-friendly context | S–M |
| **4. Trust** | Ticket events, claims, optimistic concurrency, verify/review evidence import, completion gate | Multi-agent safety and audit trail | L |
| **5. Surface** | Tauri 2 read-only shell; full reader pending | Only worth it once the data is worth reading | L |

The Tauri shell is a scaffold, not a phase 5 completion. Do **not** build the
full reader before phase 1 has been used for two weeks. A beautiful UI over a
stale dataset teaches the wrong lesson.

---

## 6. What not to build

- **A hosted service or billing business.** The backend is local; do not add an
  account or default URL until the local loop is proven.
- **PocketBase, an HTTP API, members, permissions or share links.** Access is Git
  access to Markdown.
- **A web UI or realtime collaboration.** A reader can come later.
- **More dashboards or charts.**
- **Chat inside folio.**
- **Embeddings/RAG.** Local search is enough; revisit when recall fails.
- **A second editor data model.** Markdown is the contract.
- **Presence and typing indicators.**
- **A generic workflow engine.**
- **An MCP server or an MCP tool per CLI command.** MCP is out of scope for this version; do not add a second protocol surface.

---

## 7. Decisions for the maintainer

1. **Single-player first or team first?** Recommendation: single-player first
   (hooks, init, compact resume). Team features follow once a person uses it
   daily.
2. **Is there a hosted product?** Recommendation: no. The workspace is local and
   portable; Git is the sharing and sync layer. A hosted service is a different
   product and a different company.
3. **How much automation is acceptable?** Hooks that write drafts are safe.
   Hooks that call a model at every stop cost money and can be wrong. Default to
   deterministic drafts; make summaries opt-in.
4. **Is the review tool in scope for the first release?** It is the strongest
   evidence story but a second binary. Publish links/evidence first; full
   integration later.
5. **Does the agent get a distinct identity?** There is no auth. Record
   provenance metadata now; scoped agent tokens are not applicable until a
   multi-user server exists.

---

## Appendix A — Compact resume format

`folio resume <ticket> --compact` should be deterministic, capped at ~1,200
tokens, and ordered so truncation removes the least important lines first.

**Status (2026-12-29).** `--compact` exists with fixed per-section limits. The
token budget (4,800 characters) and the truncation order are done.

```
ticket: oauth-callback-rejects-state · "OAuth callback rejects state on retry"
project: acme-web
status: in_progress · high · size 3
note: "Provider retries the callback; state must survive."
progress: 4/7 children done
checkout: feat/oauth-state @ a1b2c3d (clean)
handoff: 2h ago (draft)

## State
- callback validates state before exchange; retry path still fails

## Next
- persist state per attempt (see child "state store")
- add a retry test

## Traps
- dev seed has an empty state cookie

## Open children (3)
- state store — open, high
- retry test — open
- logout clears state — in_progress

## Evidence
- no verify run recorded
- no review recorded

## Pointers
- doc: "OAuth provider quirks" (oauth-provider-quirks)
- ADR-0007: "State per attempt, not per session"
- last log: "Callback validates state" (2d ago)
```

Truncation order when over budget: pointers → evidence → open children (keep the
first three) → state (keep the first line). Never drop the header, note, next
step or traps list.

---

## Appendix B — Hook contract

- Hooks are shell commands with a 2-second budget, silent on failure, disabled by
  `FOLIO_HOOKS=0`.
- `session-start` reads the host payload on stdin; uses `CLAUDE_PROJECT_DIR` when
  set, else the process working directory; resolves the ticket; prints the
  host's additional-context JSON; exits 0 with no output when nothing resolves.
- `pre-compact` writes a checkpoint log (`meta.source = "hook"`, kind `log`),
  never a handoff.
- `stop` writes or updates the draft handoff keyed by session id; never blocks.
- A hook must never print to stdout except the host's expected JSON.
- Hook errors go to `.folio/`, not the agent's context.

---

## Appendix C — MCP

MCP is explicitly out of scope for this version. The CLI and the generated
agent instruction block are the only interfaces. Revisit a protocol adapter only
if shell access becomes a real adoption barrier.

---

## Appendix D — Provenance fields

| Where | Field | Values |
| --- | --- | --- |
| Entry `meta` | `source` | `cli`, `hook`, `capture`, `folio-verify`, `folio-review` |
| Entry `meta` | `agent` | `claude-code`, `codex`, `cursor`, `human`, `unknown` |
| Entry `meta` | `session` | host session id or local ULID |
| Entry `meta` | `draft` | `true` when generated, not curated |
| Entry `meta` | `run_id` | verify/review run id when applicable |
| Ticket event | `kind`, `from`, `to`, `actor`, `source`, `at` | see 4.5 |
| Claim | `actor`, `session`, `until` | see 4.6 |

There is no server to stamp provenance. The CLI records the claim; the UI and
`skills` label it as a claim, not verified identity.
