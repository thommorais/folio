# folio for Claude Code and Codex

**Value, latent issues, and proposed solutions**

Status: proposal · Companion: [UI redesign brief](../ui/redesign-brief.md)

---

## 1. Verdict

folio has real value for developers using Claude Code or Codex, but not the
value the surface suggests. It is not "memory for an agent". Agents already
have project files, session resume and compaction. It is **agent-agnostic,
human-reviewable project memory with evidence**: a ticket that carries its own
handoff, decision record, verification run and review findings, readable by a
human and by the next agent — whichever agent that is.

That is defensible, and no mainstream coding agent ships it as a portable,
human-reviewable artifact. But today it is latent, because it
depends on the agent choosing to use it at the two moments it is weakest: the
start of a session, and the end of one.

Two sentences decide the roadmap:

> If the agent forgets `folio resume` and `folio stop`, the dataset rots —
> which is the failure the product exists to prevent.
>
> If a solo developer on one repo with one agent cannot feel the benefit in the
> first hour, they will not keep a second brain for the agent.

So the next work is not more surfaces. It is **closing the loop** (automatic
context in, automatic capture out), **removing setup friction** (one command,
MCP, any agent), and **proving the benefit** (instrumentation and a benchmark).

---

## 2. The value that is real

### 2.1 Jobs where folio beats the native stack

| Job | Native Claude Code / Codex | folio | Verdict |
| --- | --- | --- | --- |
| Remember project rules | `CLAUDE.md`, `AGENTS.md` | Docs, journal, knowledge | Native is faster and better for the first hour |
| Resume yesterday's session | `/resume`, `--continue`, compaction summary | Curated handoff with state, next step, traps, branch/commit/PR and a **drift warning** | folio wins when the next session is days later, or a different agent |
| Decompose multi-week ambiguous work | Plan mode, todo lists | Tickets, child trees, blockers, a `map` frontier (takeable / blocked / claimed) | folio wins on structure; heavier for small work |
| Record a decision | Chat scrollback | ADR with context, options, pros/cons, rationale, versions; an **interview** that grills you first | folio wins clearly |
| Prove the work | Run the commands yourself | `folio-verify` writes its run log to the ticket; `folio-review` adds independent review, findings and human authority | folio wins on auditability |
| Share with a teammate or client | Session links, repo access; no structured read-only view | Share links, project UI, members | folio wins |
| Continue in a different agent | Each agent's memory is its own; no shared, structured record | One store any agent that can run a shell can read and write | The strongest differentiator against native features |

### 2.2 The one thing the mainstream agents do not ship

A work item that carries its own:

1. **handoff** written for the next session (not a lossy compaction summary),
2. **decision** with the alternatives that were rejected and why,
3. **verification evidence** (measured checks, not model claims),
4. **independent review findings** and a human decision,
5. **history** that survives the agent, the model and the tool.

Claude Code and Codex are single-player and single-vendor. folio is multiplayer,
multi-agent, and human-curated. That is the product.

### 2.3 Who it is for, and who it is not for

**Strong fit**

- A team (2+) where several sessions and agents touch the same repository.
- Long-lived projects where decisions must outlive the chat.
- Agencies: the client/domain model and read-only share links are a real fit.
- Anyone who uses more than one agent (Claude Code for some work, Codex for
  others) and wants one record.
- Work that needs an audit trail: regulated codebases, client work, handovers.

**Weak fit (today)**

- A solo developer, one agent, one repo, short tasks. The native stack plus a
  notes file covers 80% of it with none of the setup.
- A team unwilling to install a Go binary and keep an account or a server
  (the CLI defaults to a hosted URL, but self-hosting is documented).
- Work where the agent never runs `verify`, because then there is no automatic
  trace at all.

---

## 3. The six latent issues

These are not bugs; they are product-design gaps that cap adoption. Each one is
a place where the intended value leaks.

| # | Issue | Symptom | Evidence in the repo | Cost |
| --- | --- | --- | --- | --- |
| 1 | **Pull, not push** | Nothing reaches the agent unless it remembers to ask | The Claude Code plugin ships only a skill (`apps/cli/plugin`); the verify plugin already ships `SessionStart` and `PreToolUse` hooks — the pattern is proven but unused for folio | The dataset goes stale silently |
| 2 | **Session-end friction** | Handoffs get skipped exactly when context is thinnest | `folio stop` requires a prose note and an outcome (`succeeded` or `failed`), and refuses on a dirty tree | The highest-value record is the one least likely to exist |
| 3 | **Setup cost and reach** | Few finish installing; Codex users are unsupported | Go binary + account/token + plugin; self-hosting is an extra step; no `folio init`; no MCP; no `AGENTS.md` path | Adoption ceiling before value is reached |
| 4 | **Concept sprawl** | Agents pick the wrong record kind | Many record types; five entry kinds (`journal`, `doc`, `log`, `handoff`, `resolution`) for one `POST /entries` | Noisy data and a confusing UI |
| 5 | **No provenance** | "What did the agent do?" cannot be answered | Every write is attributed to the human token; no agent/model/session source; no status events | The audit trail is weaker than it looks; the UI cannot show a true timeline |
| 6 | **No evidence it works** | Adoption rests on belief | No instrumentation, no benchmark, no published numbers | No reason to switch, no way to improve |

A seventh, smaller issue: **no coordination between agents**. Two sessions can
edit or hand off the same ticket and silently overwrite each other. It matters
as soon as the first six are fixed, because automatic capture makes concurrent
sessions more likely, not less.

---

## 4. Proposed solutions

Each proposal states what to build, the mechanics, the effort (relative:
**S** ≈ 1 day, **M** ≈ 3–5 days, **L** ≈ 1–2 weeks), how to accept it, and the
risk. They are ordered by leverage, not by ease.

### 4.1 Automatic session boundaries (hooks)

**The issue.** The value depends on a habit: call `resume` at the start, `stop`
at the end. Agents forget, especially at the end of a long session.

**Proposal.** Treat session boundaries as the integration point, not the CLI
invocation. Add a `folio hook` command family and ship it in the Claude Code
plugin. The commands are also callable by hand, so nothing is Claude-specific
at the core.

```
folio hook session-start    # SessionStart
folio hook pre-compact      # PreCompact
folio hook stop             # Stop
folio session start|end     # manual equivalents
```

**Mechanics.**

1. `folio session start [--ticket <slug|id>]` resolves, in order:
   an explicit ticket, `FOLIO_TICKET`, the active session marker for the
   canonical working directory, a branch match (`feat/<slug>`, `<slug>/...`),
   or the single `in_progress` ticket in the bound project. If several
   candidates remain, it prints them and does not guess. It writes a session
   marker in the folio config dir (never in the repo) and prints the compact
   resume.
2. `folio hook session-start` reads the host payload on stdin (cwd, session id,
   transcript path where the host provides it), calls the resolver in-process,
   and prints the host's `SessionStart` additional-context JSON. If no ticket
   resolves, it prints a single line: `folio: no ticket bound — run folio session start`.
3. `folio hook pre-compact` appends a checkpoint log (the last verified change,
   open questions, files touched) so a compaction cannot erase the session's
   work from the record.
4. `folio hook stop` writes a **draft** handoff with an outcome (section 4.2)
   and exits 0. It never blocks the turn.
5. Hooks are defensive: `FOLIO_HOOKS=0` disables everything; a hard 2-second
   timeout; a fast-fail path (≤500 ms) when the API is unreachable; silent
   failure (debug text only with `FOLIO_DEBUG=1`).

Plugin configuration follows the shape already used by the verify plugin:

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
`folio init --agent codex`, plus a wrapper instruction: "call `folio session
start` before your first action and `folio session end` before you finish".
If Codex exposes lifecycle hooks later, the same `folio hook` commands plug in
without a new surface.

**Effort.** M (the resolver and compact renderer are the bulk; the hook wrappers
are small).

**Acceptance.**

- On a bound ticket, a new Claude Code session receives the resume in context
  with zero tool calls, in under 2 seconds.
- With no ticket bound, the session is unaffected and shows one hint line.
- With folio down, the session starts normally within 500 ms and the hook is
  invisible.
- A session that ends via the host produces a draft handoff without the user
  typing anything.
- `FOLIO_HOOKS=0` removes every hook effect.

**Risk.** Hook APIs change between host versions. Keep the hook commands as the
stable interface and let the plugin JSON change; pin the plugin version; test
against the installed host. Transcript formats are host-private — never depend
on them for the *only* path (git fallback must always work).

---

### 4.2 Draft-first capture (`stop`)

**The issue.** `folio stop` asks for a three-part prose briefing and an outcome
at the end of a session, and refuses on a dirty tree. That is the worst possible
moment to ask for writing.

**Proposal.** Make the handoff **draft-first**: the tool builds a draft from
evidence it already has, and the agent or human edits it. Never require a blank
page.

```
folio stop <ticket> --outcome <succeeded|failed> [--draft|--auto] \
           [--from <transcript>] [--summarize] [--yes]
folio stop <ticket> --outcome succeeded - <<'EOF'   # today's path stays
EOF
```

**Outcome.** `--outcome` is required. `failed` means the session could not
finish its step; finished work with bad results is still `succeeded`. The value
goes in the handoff `meta`, and `resume` prints it. A host hook that writes the
draft supplies `succeeded` for a normal turn end and `failed` only when the
turn errored.

**Mechanics.**

1. **Deterministic draft (always, no model).** Compose a markdown skeleton:
   - `## State` — branch, HEAD, commits since the previous handoff, changed
     files (top 10 by churn), and the last assistant message if a transcript is
     available;
   - `## Next` — open children titles, the plan's next step, and any
     `next:` line found in the previous handoff;
   - `## Traps` — check failures from the latest verify run, uncommitted paths,
     drift between the handed-off checkout and the current one;
   - `## Evidence` — the latest verify run id and pass/fail counts.
2. **Optional summary.** `--summarize` uses the existing LLM layer in
   `apps/verify/internal/llm` with a fixed prompt and `--max-budget-usd`, to
   turn the draft into three terse paragraphs. Off by default; the raw evidence
   path never requires a model or network call beyond folio.
3. **Dirty trees.** `--auto` records `dirty: true` and the paths in the entry
   `meta` instead of refusing, and says so in the draft. `--allow-dirty` keeps
   today's explicit behavior.
4. **Draft marker.** The entry `meta` carries `{"draft": true, "source": "hook"}`
   and `resume` labels it "draft handoff". A human edit (or `--yes`) clears it.
5. **Idempotency.** A session-end hook that runs twice updates the same draft
   (keyed by session id) rather than writing two handoffs.

**Effort.** S–M (the draft renderer is the work; `--summarize` is a wiring job
on top of an existing LLM package).

**Acceptance.**

- A session can be closed with zero typing and produce a handoff that names the
  outcome, the branch, the changed files and the open children.
- The next `resume` shows it, labelled draft, and a human can edit it in the UI
  or with `folio journal update <id>` (which already updates any entry,
  despite its name).
- No transcript content leaves the machine unless `--summarize` is explicit.
- A dirty tree never blocks an automatic stop, and the dirty paths are visible
  in the handoff.

**Risk.** A draft that looks authoritative but is wrong is worse than no
handoff. Mitigate with the `draft` label, a visible "edit before relying on
this" line, and by keeping the deterministic evidence section separate from the
model summary. Also: transcripts contain secrets. Default to git + entry
evidence; summarize locally or with explicit consent; never store raw
transcripts server-side.

---

### 4.3 One-command onboarding, and MCP for every agent

**The issue.** Today, installing folio means: Go binary, an account (the CLI
defaults to a hosted URL; self-hosting is documented separately), `folio login`,
`folio use --here`, `folio plugin install`. A Codex user has no documented path
at all. Most developers stop before the first handoff.

**Proposal.** One idempotent command that wires the agent environment, and a
local MCP server as the vendor-neutral interface.

```
folio init [--project <client/domain/slug>] [--agent claude|codex|both]
           [--mcp] [--git] [--read-only] [--force]
```

**`folio init` steps** (each skippable and idempotent):

1. Resolve or create the project; `folio login` if there is no token.
2. Bind the current directory (reuse `config.Bind`; binding stays in the config
   dir, not a repo dotfile).
3. Write an agent block between markers, never touching the rest of the file:

   ```md
   <!-- folio:start -->
   ## folio
   Before your first action: `folio session start`.
   Before you finish: `folio session end`.
   Read the full guide with `folio skills get`.
   <!-- folio:end -->
   ```

   into `CLAUDE.md`, `AGENTS.md`, or both.
4. Install the Claude Code plugin (reuse `setup.Write` + `setup.Register`) or
   register the MCP server.
5. Register MCP:
   - Claude Code: `claude mcp add folio -- folio mcp` when the CLI is present;
     otherwise write the project `.mcp.json`.
   - Codex: register the same command in Codex's MCP server configuration.
6. Optionally install git hooks (`prepare-commit-msg`, `post-commit`) that
   attach commits to the active session.
7. Print a report of what changed, what was already correct, and the exact next
   command.

**`folio mcp`** is a stdio JSON-RPC server over the same client and config.
The CLI stays canonical; MCP is a thin adapter, not a second implementation.

Core tools (keep the surface small):

| Tool | Purpose |
| --- | --- |
| `folio_context` | Task bundle for a ticket or project, with a token budget |
| `folio_resume` | The compact handoff/next/traps view |
| `folio_search` | Project or global FTS search |
| `folio_tickets_list` | Filtered list (status, assignee, parent, plan, tags) |
| `folio_ticket_get` | One ticket with links and progress |
| `folio_ticket_update` | Status, note, assignee, tags, parent, size, priority |
| `folio_note_write` | One write verb with kind inferred (see 4.4) |

Optional, later: `folio_ticket_create`, `folio_doc_write`,
`folio_decisions_list`, `folio_interview_pending`, `folio_interview_answer`,
`folio_verify_latest`, `folio_session_end`.

Resources: `folio://tickets/{id}`, `folio://docs/{slug}`,
`folio://knowledge/{slug}`. Every tool returns the same compact markdown/JSON
as the CLI, so token budgets are shared.

`--read-only` exposes only the read tools, for cautious setups and for reviewer
agents.

**Effort.** M for init + the first seven tools; M again for Codex config and
the read-only mode.

**Acceptance.**

- On a fresh machine, `folio init` + one command connects Claude Code, and the
  agent can read a ticket and write a note without a shell.
- A Codex session can do the same through MCP + `AGENTS.md`.
- Running `folio init` twice changes nothing but the report.
- `folio doctor` verifies token, binding, plugin, MCP registration and hook
  install in one screen.

**Risk.** MCP churn and tool-surface sprawl. Pin the protocol version, ship
seven tools, and keep the CLI as the source of behavior. Two integration paths
(CLI and MCP) must share one code path, or they will drift.

---

### 4.4 Agent-facing verbs, typed records underneath

**The issue.** An agent writing a note has to choose among five entry kinds
across several commands (`worklog`, `journal`, `doc`, `stop`, `ticket resolve`).
It will choose wrong, and the UI already shows the cost: docs disappear into
the journal list, and handoffs are buried as logs.

**Proposal.** One write verb for agents, inference for the kind, typed records
underneath for the API and the UI.

```
folio note "<markdown>" --ticket <id>|--plan <id> [--kind auto|log|journal|doc|handoff|resolution]
folio note --file - --ticket <id>          # stdin
folio note "<markdown>" --project          # project journal
folio entry update <id> [--body -]         # rename of journal update; edits any entry
```

Inference rules, in order:

1. `--kind` wins if given.
2. Closing with an answer (`folio ticket resolve`) → `resolution`.
3. Session end (`--session-end` or `folio session end`) → `handoff`.
4. Explicit `--doc` or `--title` on a long-lived page → `doc`.
5. Attached to a ticket or plan with no title → `log`.
6. Otherwise → `journal`.

Keep `worklog`, `journal`, `doc`, `stop` and `ticket resolve` as entry points
so nothing breaks; `note` is the one the agent guide teaches. Put a one-page decision table in `folio skills get`:

| You want to… | Run |
| --- | --- |
| Record what happened in this session | `folio note "…" --ticket <id>` |
| End the session for the next agent | `folio session end` |
| Write a page to keep | `folio doc write "<title>"` |
| Close a decision ticket | `folio ticket resolve <id> "<answer>"` |
| Record something project-wide | `folio note "…" --project` |

**Effort.** S–M.

**Acceptance.** Given only `folio skills get`, an agent picks the intended verb
in a scripted evaluation of 20 scenarios at least 18 times. `AGENTS.md` and the
plugin skill name only `note` and `session end`, not the five kinds.

**Risk.** Inference can still be wrong; make it visible in the output ("wrote a
log") and allow an edit-in-place path. Do not remove the explicit commands.

---

### 4.5 Provenance and status events

**The issue.** Every write is `created_by` the human account. The product cannot
answer "what did the agent do", and the UI cannot show a real timeline.

**Proposal, phase A — provenance with no migration.** `Entry.Meta` already
exists, is persisted as JSON and is exposed by the API. Use it now.

Every write stamps:

```json
{
  "source": "cli|web|mcp|hook",
  "agent": "claude-code|codex|unknown",
  "model": "optional",
  "session": "host session id or local uuid",
  "cwd": "/abs/path",
  "draft": true
}
```

The CLI detects the host from the environment (`CLAUDECODE`, Codex variables)
and accepts `--agent`/`FOLIO_AGENT` overrides. The server stamps `source` from
a header (`X-Folio-Source`) so a client cannot silently omit it, and keeps
`agent` as the caller's claim, labelled as such.

Use it immediately for:

- verify logs: `{"source":"folio-verify","run_id":…,"checks":{"pass":n,"fail":n}}`
  (verify already writes the log; add the structured meta);
- handoffs: `folio stop` already writes `commit` and `uncommitted` into
  `meta`, so the mechanism is proven — extend the same map with `source`,
  `agent`, `session` and `draft`;
- review findings published as tickets (4.7);
- handoff drafts versus curated handoffs;
- a filter in the UI: "by Claude Code", "by you".

**Proposal, phase B — issue events.** Add one append-only collection:

```
issue_events {
  project, issue,
  kind: created|status|note|assignee|parent|link|archive|claim,
  from, to,
  actor, source, agent, at,
  meta
}
```

Write it in the service layer in the same call as the mutation, expose
`GET /issues/{issue}/events`, and use it for the ticket timeline and the
project activity feed. Backfill nothing: start at the migration and label the
ticket "history begins <date>". The UI brief already needs this to stop
fabricating "child closed" from `updatedAt`.

**Effort.** A: S. B: L (migration, service writes, API, UI).

**Acceptance.**

- For any new event, the ticket timeline answers who changed what, when, from
  what, and through which agent.
- No pre-migration event is invented.
- The UI can distinguish an agent draft from a human-edited handoff.

**Risk.** Direct REST or PocketBase admin writes bypass the service unless the
same logic lands in PB hooks. Note the gap in the UI rather than pretending the
trail is complete. Events duplicate data; keep them small and derived-only
where possible.

---

### 4.6 Claims and concurrency

**The issue.** Two agents (or an agent and a human) can work the same ticket and
overwrite each other's note, handoff or status. Automatic capture makes this
more likely.

**Proposal.** Advisory leases plus optimistic concurrency. Do not build a
distributed lock; make conflicts visible and cheap to resolve.

```
folio claim <ticket> --ttl 30m [--session <id>]
folio release <ticket>
folio claims [--project <ref>]
```

- A claim is `{issue, user, session, until}`. A second live claim on the same
  ticket is refused unless `--force`.
- `session start` claims automatically when configured; `session end` releases.
- Expired claims are ignored. The UI shows "claimed by @ana until 14:32" and a
  "take over" action.
- Writes send `If-Match` with the ticket's `rev` (or `updatedAt`). A stale write
  returns 409 with the current record, and the CLI prints the difference.
- Adding `rev int` to issues is a small migration; alternatively use
  `updatedAt` with second precision, which is weaker but free.

**Effort.** M.

**Acceptance.**

- Two sessions on one ticket get a clear conflict instead of a silent
  overwrite.
- A crashed session's claim expires without manual cleanup.
- `--force` is the only way to take over, and it is recorded in the issue events
  once those exist.

**Risk.** Leases deadlock well-meaning users. Keep TTLs short (15–30 min),
always show the holder, and make `--force` one flag away.

---

### 4.7 Close the quality loop (verify + review)

**The issue.** The best evidence in the product is not wired into the work.

**Proposal.** Make evidence a first-class part of the ticket, and let review
findings become work.

1. **Verify evidence.** It already writes a work log. Add the structured `meta`
   above, a `folio-verify latest` summary, and a ticket-row badge ("verified
   4h ago: 12 pass, 0 fail") instead of a claim.
2. **Review findings.** `folio-review publish <review> --into folio` creates one
   child ticket per confirmed finding under the reviewed ticket (or the plan),
   with `meta.source = "review"`, the evidence, and the reviewer's location.
   The human decision (`folio-review decide`) is recorded as an ADR proposal or
   a resolution entry, linked to the review.
3. **A completion gate (opt-in).** `folio ticket update <id> --status done`
   refuses when the project opts in and there is no passing verify run after the
   last handoff. `--force` records why.
4. **Resume includes evidence.** The handoff draft lists the latest run and any
   open review findings under `## Evidence`.
5. **Reviews in the feed.** A review that waits on a human already reaches the
   desktop needs-you feed (`awaiting_human`, `needs_human`) and carries the
   command that records the decision. Keep that link and show it on the ticket.

This is the most defensible loop in the product: a ticket is done when it is
verified, reviewed and decided — not when the agent says so.

**Effort.** S for evidence meta; M for publish-in; S for the gate.

**Acceptance.**

- A closed decision ticket shows its answer, its verify evidence and the review
  decision in one place.
- A confirmed review finding appears as a child ticket with a link back to the
  review.
- The gate can be enabled per project and produces an actionable refusal.

**Risk.** Review records are local NDJSON until phase 4 of the review proposal;
publishing before that is a one-way copy. Start with a link and the evidence,
not a full sync.

---

### 4.8 Prove it: instrumentation and a benchmark

**The issue.** There is no number that says folio helps.

**Proposal.** Instrument the loop locally, then run a small, honest benchmark.

**Instrumentation.**

- `folio stats --since 30d`: resumes per day, sessions that ended with a
  handoff (auto vs manual), stale tickets (no log in 14 days), median time from
  session start to first log, tokens returned by `resume --compact` (estimated),
  and claims conflicts.
- `folio doctor`: token, project binding, plugin version, MCP registration,
  hook install, last resume age, last handoff age.
- Optional local event file (no telemetry by default) that a benchmark script
  can read.

**Benchmark design.**

- 6 tasks on 2 repositories, 2 conditions (native stack vs native + folio),
  counterbalanced order.
- Measures: tokens to restore context in a fresh session; time to the first
  correct action; repeated questions; sessions ending with a handoff; review
  findings and rework.
- Success thresholds to publish: **50% fewer tokens to restore context**,
  **≥80% of sessions ending with a handoff**, **<10% repeated questions**.
- Publish the protocol and the raw numbers in `README.md`. If the numbers are
  bad, say so; that is how the roadmap gets corrected.

**Effort.** S–M.

**Risk.** Benchmarking agents is noisy. Use the same model, temperature and
task; report variance; prefer a within-subject design.

---

## 5. Sequencing

Ship in this order. Each phase is usable on its own, and phase 1 is the gate:
if automatic session boundaries do not work, nothing later matters.

| Phase | Ships | Why now | Effort |
| --- | --- | --- | --- |
| **0. Measure** | Entry `meta` stamping, `folio stats`, `folio doctor`, baseline run | Know the starting point before changing behavior | S |
| **1. Close the loop** | `folio session start/end`, `folio hook *`, draft-first `stop`, Claude plugin hooks | Removes the "remember to use it" dependency; makes the dataset grow by default | M |
| **2. Reach** | `folio init`, `folio mcp`, `AGENTS.md` + Codex, `--read-only` | Turns install from a project into a command; makes it agent-agnostic | M |
| **3. Simplify** | `folio note` with kind inference, `resume --compact` with a budget | Fewer wrong writes; agent-friendly context | S–M |
| **4. Trust** | Issue events, claims, optimistic concurrency, verify/review evidence, completion gate | Multi-agent safety; the audit trail the UI needs | L |
| **5. Surface** | The UI redesign in `../ui/redesign-brief.md` | Only worth it once capture is automatic and the data is worth reading | L |

Do **not** start phase 5 before phase 1 has been used for two weeks. A beautiful
UI over a stale dataset teaches the wrong lesson.

---

## 6. What not to build

- **A billing business.** Not until the loop is proven. A free hosted project
  may still be the best on-ramp; charging for it is a different company.
- **More dashboards or charts.** The UI brief already argues this.
- **Chat inside folio.** Agents already have the chat; folio stores its result.
- **Embeddings/RAG.** SQLite FTS5 with a title boost and prefix matching is
  enough, and it works for pasted errors. Revisit only when recall fails on real
  queries.
- **A second editor data model.** Markdown strings are the contract.
- **Presence and typing indicators.** No server support, little value.
- **A generic workflow engine.** The record types are already at the limit.
- **An MCP tool per CLI command.** Keep the seven core tools.

---

## 7. Decisions for the maintainer

1. **Single-player first or team first?** Recommendation: single-player first
   (hooks, init, MCP, compact resume). Team features (events, claims,
   notifications) follow once a person uses it daily.
2. **Is the hosted URL a product or a demo?** The CLI already defaults to
   `https://folio.journ.app`. Decide whether that instance is the supported
   on-ramp (with a free single project) or whether self-hosting is the only
   path. Right now it is ambiguous, and ambiguity is a setup bug.
3. **How much automation is acceptable?** Hooks that write drafts are safe.
   Hooks that call a model at every stop cost money and can be wrong. Default to
   deterministic drafts; make summaries opt-in.
4. **Is the review tool in scope for the first release?** It is the strongest
   evidence story, but it is a second binary and a second install. Recommendation:
   publish into folio as links first, full integration later.
5. **Does the agent get a distinct identity?** A scoped agent token or a
   `source: agent` field changes the audit story. It also changes auth. Recommend
   provenance metadata now, scoped tokens in phase 4.

---

## Appendix A — Compact resume format

`folio resume <ticket> --compact` should be deterministic, capped at ~1,200
tokens, and ordered so truncation removes the least important lines first.

```
ticket: oauth-callback-rejects-state · "OAuth callback rejects state on retry"
project: acme/web/folio
status: in_progress · high · size 3 · @ana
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
- verify: 1 failing check in api suite

## Open children (3)
- state store — open, high
- retry test — open
- logout clears state — in_progress

## Evidence
- folio-verify run 7f3: 12 pass, 0 fail (4h ago)
- review 9c1: 2 confirmed findings, needs_human

## Pointers
- doc: "OAuth provider quirks" (oauth-provider-quirks)
- ADR-0007: "State per attempt, not per session"
- last log: "Callback validates state" (2d ago)
```

Truncation order when over budget: pointers → evidence → open children (keep
the first three) → state (keep the first line). Never drop the header, the
note, the next step or the traps list; those are the reason to call resume.

## Appendix B — Hook contract

- Hooks are shell commands with a 2-second budget, silent on failure, disabled
  by `FOLIO_HOOKS=0`.
- `session-start` reads the host payload from stdin; uses `CLAUDE_PROJECT_DIR`
  when set, else the process working directory; resolves the ticket; prints the
  host's additional-context JSON; exits 0 with no output when nothing resolves.
- `pre-compact` writes a checkpoint log (`meta.source = "hook"`, kind `log`),
  never a handoff.
- `stop` writes or updates the draft handoff keyed by session id; never blocks.
- A hook must never print to stdout except the host's expected JSON, or it will
  corrupt the host protocol.
- Any hook error is logged to the folio config dir, not to the agent's context.

## Appendix C — MCP surface

Seven tools, shared with the CLI implementation: `folio_context`,
`folio_resume`, `folio_search`, `folio_tickets_list`, `folio_ticket_get`,
`folio_ticket_update`, `folio_note_write`.

Properties of every tool:

- returns compact markdown by default and a stable JSON shape with
  `format: "json"`;
- accepts a `budget` hint where it can truncate;
- inherits the local token and project binding, with an explicit override;
- refuses writes when the server says the role cannot write, with the same error
  shape as the CLI;
- `--read-only` removes the write tools (`folio_ticket_update`,
  `folio_note_write`).

## Appendix D — Provenance fields

| Where | Field | Values |
| --- | --- | --- |
| Entry `meta` | `source` | `cli`, `web`, `mcp`, `hook`, `folio-verify`, `folio-review` |
| Entry `meta` | `agent` | `claude-code`, `codex`, `cursor`, `human`, `unknown` |
| Entry `meta` | `session` | host session id or a local uuid |
| Entry `meta` | `draft` | `true` when the handoff was generated, not curated |
| Entry `meta` | `run_id` | verify/review run id when applicable |
| Issue events | `kind`, `from`, `to`, `actor`, `source`, `at` | see 4.5 |
| Claims | `user`, `session`, `until` | see 4.6 |

Server behavior: stamp `source` from `X-Folio-Source`; keep `agent` as a
claim and label it as such in the UI; never infer provenance from an account
name.
