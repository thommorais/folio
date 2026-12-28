# Nowledge Mem teardown — what folio should borrow

**Findings and adoption plan**

Status: proposal · Sources checked 2026-12-02 · Related: [automatic capture](automatic-capture.md), [agent value](agent-value-and-solutions.md)

Sources: [mem.nowledge.co](https://mem.nowledge.co), [community repo](https://github.com/nowledge-co/community), [integrations.json](https://github.com/nowledge-co/community/blob/main/integrations.json), [plugin guide](https://github.com/nowledge-co/community/blob/main/docs/PLUGIN_DEVELOPMENT_GUIDE.md), [behavioral guidance](https://github.com/nowledge-co/community/blob/main/shared/behavioral-guidance.md).

Based on public docs and the community repo as of 2026-12-02. Behavior behind the
product may differ from what is documented.

**Implementation status (checked 2026-12-28).** None of the borrow list is
implemented. Each item is a child ticket of `product-gaps-nowledge-borrow-list`
in the `folio` project. Two parts of this doc are out of date:

- Sections 3, 5 and 7 name Go files (`*_service.go`), PocketBase HTTP routes
  (`GET /api/folio/context`) and MCP. folio is now a Rust CLI over Markdown, and
  [agent-value-and-solutions](agent-value-and-solutions.md) section 6 rules out
  HTTP APIs and MCP. Map each idea to the Rust crates before building it.
- Section 2 marks threads as planned. Claude Code capture now exists; see
  [automatic-capture](automatic-capture.md).

---

## 1. Verdict

Nowledge Mem is the most directly useful product to study for folio. It shares
the cross-tool memory thesis, but it has already solved three things folio has
not:

1. **Packaging.** A registry-driven integration layer with per-host install,
   detection, capability flags and an explicit autonomy contract.
2. **Honesty.** Every host declares whether it provides full capture, a handoff
   summary, import-only, or nothing — and the docs refuse to overclaim.
3. **Distillation.** Raw conversations become typed, importance-ranked,
   connected knowledge, instead of staying as an archive.

Folio should borrow the **operating system**: the integration contract, the
context bundle, the distillation pipeline, the evolution/crystal/flag layer, and
the verification loop. It should **not** borrow the full knowledge-graph
ontology, the built-in agent, the large connector matrix, or vector-first
search.

Keep folio's differentiator: typed work (tickets, plans, ADRs, verification
evidence). Use these patterns to make that layer automatic and legible.

### The five best ideas, in order

1. **Autonomy contract + integration registry** (`automatic | guided | manual`;
   `full | handoff | import | none`).
2. **Universal connect prompt** (`Read https://…/SKILL.md and install …`).
3. **Normalized hook observation + capture queue** with `enqueued | skipped |
   rejected` acknowledgements.
4. **Context Bundle + Working Memory + Preview** at session start.
5. **Distillation with speaker attribution**, then **evolution edges, flags and
   crystals** on top of the durable records.

---

## 2. What Nowledge Mem is

A local-first (also cloud and team) memory application for AI tools. Its
surfaces map cleanly to concepts folio knows:

| Mem surface | What it holds | folio equivalent |
| --- | --- | --- |
| **Memories** | Atomic durable knowledge: fact, preference, decision, plan, procedure, learning, context, event | Knowledge notes, ADRs, docs, ticket notes |
| **Threads** | Captured conversations from any AI tool | The session/event stream in [automatic-capture](automatic-capture.md) (planned) |
| **Library** | Whole documents (PDF, DOCX, XLSX, Markdown, code, URLs) | Docs, knowledge notes |
| **Graph** | Entities, relationships, evolution, communities | Wayfinder graph today; no knowledge graph |
| **Spaces** | Ambient memory lanes for a project, agent or workspace | Client/domain/project |
| **Context** | Preview of what each AI receives: profile, identity, rules, space, Working Memory | `resume --compact` (planned) |
| **AI Now** | Built-in agent | Out of scope for folio |
| **Connectors** | Plugins, MCP, browser capture, import | CLI and plugin today; MCP planned |

Three product ideas stand out:

- **Memory compounds across tools.** One store shared by Claude Code, Codex,
  Cursor, Gemini CLI, Copilot CLI, and web chat.
- **Full capture vs handoff is stated honestly per host.** "Having tools
  available is not the same as autonomous memory behavior."
- **Background intelligence** links, contradicts, evolves and synthesises
  knowledge after capture, without blocking the session.

---

## 3. Borrow list

### A. Integration layer

#### A1. Autonomy contract and registry

Their `integrations.json` is the single source of truth for every host. Each
entry records the install command, detection hint, transport, tool naming,
capabilities, supported thread-save method, and the autonomy level for bootstrap,
recall, capture and distill.

**Why folio needs it.** It is the antidote to the current failure mode: the
Claude plugin ships a skill that tells the agent to read a guide, while the UI
implies more. A registry makes the truth explicit and machine-readable.

**Folio design.** Add `integrations.json` at the repo root (or
`docs/integrations/integrations.json`) with this shape:

```json
{
  "version": 1,
  "connect": {
    "skillUrl": "https://<folio-host>/SKILL.md",
    "prompt": "Read <skillUrl> and follow the instructions to install or update folio for the AI tool I am using."
  },
  "integrations": [
    {
      "id": "claude-code",
      "name": "Claude Code",
      "category": "coding",
      "transport": "cli",
      "capabilities": {
        "context": true,
        "search": true,
        "write": true,
        "auto_capture": true,
        "pre_compaction": true,
        "handoff": true
      },
      "autonomy": {
        "bootstrap": "automatic",
        "recall": "guided",
        "capture": "automatic",
        "distill": "guided"
      },
      "thread_save": "full",
      "install": {
        "command": "folio plugin install",
        "detection": "~/.claude exists or CLAUDECODE=1"
      },
      "requires": [
        "folio CLI on PATH",
        "restart the host after install",
        "a readable transcript or hook payload"
      ]
    }
  ]
}
```

- `autonomy.*` is `automatic | guided | manual`.
- `thread_save` is `full | handoff | import | none`.
- The values describe the **target state**. The registry must reflect what the
  integration actually does before it ships; a mismatch is a bug.
- Consumers: `folio doctor`, `folio integrations list --json`, the docs site, the
  plugin READMEs, and the UI settings page. Generate them; do not duplicate the
  table by hand.
- Add a test that every plugin directory has a registry entry and every entry
  points at a real install command.

**Effort:** S. **Impact:** high — removes overclaiming and makes Codex/Cursor
support additive.

#### A2. Universal connect prompt

Mem's onboarding is one sentence pasted into any agent:

```
Read https://mem.nowledge.co/SKILL.md and follow the instructions to install
or update Nowledge Mem for the AI tool I am using.
```

The agent detects its host, runs the right install command or writes the MCP
config, verifies, and reports what changed. It is a machine-readable install
contract, not a docs page.

**Folio design.**

- Host `https://<folio-host>/SKILL.md` with a host
  detection table and exact commands.
- `folio connect` prints the same prompt and a local `SKILL.md` path for offline.
- `folio init` grows a `--connect` mode that performs the detection itself:
  write `AGENTS.md`/`CLAUDE.md`, register MCP, install hooks, bind the project,
  verify with `folio doctor`.
- Keep the CLI as the fallback for every step.
- Treat `SKILL.md` as a security surface: serve it over HTTPS from the app's own
  origin, version it with the release, and never let it point at a mutable
  branch. It is executable instructions a user will paste into an agent.

**Effort:** S–M. **Impact:** high — the cheapest distribution win in the
teardown.

#### A3. Host contract checklist before any plugin

Before writing a host integration, record what the host actually provides:
install surface, MCP support, local command execution, lifecycle events, exact
session ID, transcript path, transcript flush timing, delegated agent identity,
and a user-owned configuration override. A skill or MCP connection alone does
not grant transcript access.

**Folio design.** Add this as a PR template in `docs/integrations/CONTRACT.md`.
Every entry in `integrations.json` must answer the checklist. This is how folio
avoids shipping an integration that claims capture but only writes a summary.

**Effort:** S. **Impact:** medium — prevents a class of dishonest plugins.

#### A4. Normalized hook observation and capture queue

Mem's plugins pass one small JSON object to a shared CLI capture command. The
object is capped (16 KiB), contains no message bodies or credentials, and names
one lifecycle event:

```json
{
  "version": 1,
  "event": "session_end",
  "source_app": "claude-code",
  "session_id": "stable-host-session-id",
  "project": "/absolute/project",
  "transcript_path": "/absolute/transcript",
  "strategy": "current"
}
```

Events: `stop`, `turn_end`, `pre_compact`, `session_end`, `session_switch`,
`subagent_end`, `interrupt`. The shared CLI owns the queue and persistence; each
plugin only maps host events and handles its own process launch.

The command returns an acknowledgement, not a host response:

- `enqueued` — durable local acceptance, not an upload receipt;
- `skipped` — capture disabled;
- `rejected` — invalid input, with a reason and a nonzero exit.

The plugin must verify the result in the store; exit status alone is not proof.
Hooks fail open for the host turn when the host's contract requires it.

**Folio design.** Replace the ad-hoc `folio capture hook` plan in
[automatic-capture](automatic-capture.md) with:

```
folio capture hook --event <event> [--input-format host-json --from <host>]
```

- Read the normalized object; validate `version`, `source_app`, `session_id`,
  `event`.
- Append to the spool and return `{"status":"enqueued","queued":<n>}`.
- A background sync uploads; a separate `folio capture status` reports the
  queue.
- Never pass transcript content on the command line.
- Cap the observation, not the transcript; the parser reads the transcript
  path.

**Effort:** M. **Impact:** high — this is the capture backbone, and the ack
semantics prevent false "captured" claims.

#### A5. Pre-compaction rule and capture honesty

Mem treats compaction as a possible data-loss boundary:

- If the host exposes both a pre-compaction hook and a transcript path, capture
  there as well as at session end.
- If only post-compaction recovery exists, use it for context reload but never
  describe it as pre-compaction transcript capture.
- If there is no transcript parser, use handoff-summary language.
- Never fake `save-thread`.

**Folio design.** Encode this in `integrations.json` (`thread_save`) and in the
UI: every session shows a badge — "full session", "handoff summary", "imported",
or "no transcript". The session page must not imply more than the source
provided.

**Effort:** S. **Impact:** high — trust is the product.

#### A6. User override model

Never ask users to edit installed plugin files. Customize through the host's own
instruction surface: `AGENTS.md`, `CLAUDE.md`, `.cursor/rules/*.mdc`,
`GEMINI.md`, and similar. Bundled behavior files are reference defaults.

**Folio design.** `folio init` should write a marked block into the host's own
file, never into the plugin cache. `folio doctor` should report which override
file is active. Document the fallback when a host has no rule file.

**Effort:** S. **Impact:** medium — prevents lost customizations on update.

#### A7. Live smoke tests through real state

Their release test sends a unique marker through the host, then verifies it
appears in the store. It uses a temporary space and never passes keys as CLI
arguments.

**Folio design.** `pnpm test:integration` (or a Go test) that:

1. starts a host in a temp repo,
2. runs a tiny prompt that triggers a capture,
3. asserts a session and a marker exist via `folio search`,
4. deletes the temp project.

Run it for Claude Code first; add Codex when the adapter lands.

**Effort:** M. **Impact:** medium — catches the "hook ran but nothing captured"
class of bug.

---

### B. Context and memory layer

#### B1. Context Bundle + Working Memory + Preview

Mem separates the **Context Bundle** (identity, AI identity, space, rules,
Working Memory, pointers) from the lighter **Working Memory** briefing. It also
shows a Preview of exactly what a connected AI will receive.

**Folio design.**

- `GET /api/folio/context?project=…&ticket=…` returns a bounded bundle:

  ```json
  {
    "version": 1,
    "generated_at": "…",
    "identity": { "user": "…", "agent": "claude-code", "project": "acme/web/folio", "ticket": "oauth-callback" },
    "rules": ["…"],
    "working_memory": {
      "brief": "…",
      "active": ["…"],
      "flags": ["…"],
      "recent": ["…"]
    },
    "focus": { "handoff": "…", "next": ["…"], "traps": ["…"] },
    "pointers": [{ "kind": "doc", "id": "…", "title": "…" }],
    "budget": { "tokens": 1200, "truncated": false }
  }
  ```

- `folio context --compact` prints it; `--json` for hooks/MCP.
- `folio context preview --ticket <id>` opens the same bundle in the UI, with a
  "this is what the agent will see" label.
- Fail open: if folio is down, print nothing and exit 0.
- A read receipt: the SessionStart hook reports that context was injected.

**Working Memory** in folio is a per-project brief generated from recent
sessions, decisions, flags and next steps. Start rule-based (cheap, deterministic)
and make an LLM summary opt-in.

**Effort:** M. **Impact:** high — this is the "agent starts warm" experience.

#### B2. Standing rules and identities

Mem resolves standing rules at global, AI-identity and space level. Folio's
equivalent:

- **Global rules**: knowledge notes tagged `rule`, or a `rules.md` in the folio
  config dir (knowledge is the only record with no project fence).
- **Project rules**: a doc in the project, marked `kind: rules`, plus the
  project's `AGENTS.md` block.
- **Identity rules**: per-agent guidance (`claude-code`, `codex`).
- Resolution order: explicit flag → ticket → project → domain → global.
- Preview shows which rules won.

Do not build a second prompt engine; store rules as docs and render them into
the context bundle.

**Effort:** S–M. **Impact:** medium — answers "why did the agent do that?"

#### B3. Behavioral guidance as a versioned document

Mem keeps one canonical document that every plugin aligns to: when to read
context, when to search, when to save, the quality bar, how to handle spaces,
and how to be honest about capabilities.

**Folio design.** Add `apps/cli/guide/behavior.md` (served by `folio skills get
--reference behavior`) covering:

- when to run `folio context` / `folio resume`;
- when to search before acting;
- when to write a log vs a handoff vs a doc vs a knowledge note;
- the save quality bar (decisions, procedures, traps, evidence);
- never claim a session was captured when only a summary was written;
- never fabricate a verify result;
- what to do when folio is unreachable.

Link it from `AGENTS.md`, the plugin skill, and the docs.

**Effort:** S. **Impact:** high — this is how behavior becomes consistent
across agents.

#### B4. Typed knowledge, importance and labels

Mem memories have a primary type (`fact`, `preference`, `decision`, `plan`,
`procedure`, `learning`, `context`, `event`), labels, and importance 0.1–1.0
used in ranking and briefings. The type tells an agent how to use the record;
importance tells it what to surface first.

**Folio design.**

- Use `Entry.Meta` for `unit_type`, `importance` and `labels` on docs and
  journal entries — no migration; `meta` is already persisted and exposed.
- Knowledge is a separate collection with no `meta`, so add `unit_type` and
  `importance` fields there (or one `meta` JSON). Keep using its existing tags
  as labels.
- Add the same fields to the knowledge form and the doc editor.
- Rank search and Working Memory by `importance × recency × match`.
- Suggested mapping: ADR → `decision`; runbook/doc → `procedure`; knowledge bug
  note → `learning`; ticket note → `context`; journal → `event`.
- Labels can reuse folio tags; do not add a second taxonomy initially.

**Effort:** S. **Impact:** medium — cheap and improves every retrieval surface.

#### B5. Distillation with speaker attribution

Mem's core workflow: a thread is raw history; distillation extracts atomic,
titled durable records with type, labels, importance and graph links. For large
threads it uses a slower background pass rather than blocking import. It also
attributes the human's decisions separately from the agent's suggestions.

**Folio design.** A three-stage pipeline:

1. **Capture** — raw session events (automatic).
2. **Distill** — candidates from a session: proposed ADR, doc, knowledge note,
   ticket note, follow-up ticket. Each candidate carries:
   ```json
   {
     "kind": "decision",
     "title": "State per attempt, not per session",
     "body": "…",
     "source_event_ids": ["…"],
     "attribution": "human-decision | agent-suggestion | mixed",
     "confidence": 0.8,
     "ticket": "oauth-callback"
   }
   ```
3. **Confirm** — the human accepts, edits, or dismisses; accepted candidates
   become real records with `meta.source = "distill"`.

Rules:

- Do not create durable records silently. Propose.
- Preserve speaker attribution: an agent's recommendation is not a human
  decision. This is the single most important guard for folio's decision record.
- For large sessions, distill in the background with a budget; never block the
  import.
- `folio distill <session>` previews candidates; `--apply` writes them.
- `folio session summarize` remains the lightweight path that writes one log or
  handoff; a `context` candidate updates the ticket note rather than creating a
  new record.

**Effort:** M–L. **Impact:** high — this is what turns capture into memory.

#### B6. The verification loop

Mem's "How to know it's working" page gives a three-step proof per surface, plus
good signs and warning signs. It is onboarding and diagnostics in one.

**Folio design.** `folio doctor` should print the same kind of report:

- token and URL valid;
- project bound;
- CLI version vs plugin version;
- hooks installed and last fired;
- last captured session and its `thread_save` level;
- last `context` injection receipt;
- last `resume` and last handoff;
- one search that proves the loop.

And the docs get a "prove folio in five minutes" page: import one session, see
one diff, start a fresh agent session and confirm it recalls a decision.

**Effort:** S. **Impact:** high — adoption lives or dies on the first proof.

---

### C. Knowledge layer

This is the biggest product gap in folio, and the layer that makes the decision
record alive.

#### C1. Bi-temporal search and evolution edges

Mem links new knowledge to old with `replaces`, `enriches`, `confirms` or
`challenges`, and supports questions like "what did we believe in March?" rather
than only "what do we know now?"

**Folio design.**

- A polymorphic `record_relations` table, because entries and decisions are
  different collections:

  ```
  { id, project,
    from_kind: entry|decision, from_id,
    to_kind: entry|decision,   to_id,
    kind: replaces|enriches|confirms|challenges,
    reason, created_by, created_at }
  ```

- ADR `supersedes` becomes a `replaces` edge; generalize it to docs and
  knowledge notes.
- The timeline shows the evolution chain for a topic.
- Search gains `as_of=<date>`: return the version that was current then, plus
  the edges that changed it.
- This is the audit story agent work lacks: "we shipped this on data we had in
  March; here is what changed and when."

**Effort:** M–L. **Impact:** high — strong differentiator.

#### C2. Crystals (synthesized reference pages)

A crystal is a stable reference page synthesized from 3+ independent sources,
with citations, human confirm/dismiss, a stale flag when sources change, and a
ranking boost once confirmed.

**Folio design.**

- A crystal is a doc with `meta.is_crystal = true`,
  `meta.source_ids = [...]`, `meta.confirmed_at`, `meta.confirmed_by`.
- Formation is proposed by a background job or `folio distill --crystals`, never
  automatic-and-unreviewed.
- Require 3+ independent sources from different records (ticket, log, ADR,
  knowledge). Two is a correlation; three is a pattern.
- Sources are linked, and the doc cites them. When a source changes, mark the
  crystal stale and propose re-evaluation.
- Confirmed crystals rank higher in search; dismissed ones are down-ranked and
dimmed, but kept.

This maps almost perfectly to folio's docs, and gives the docs surface a reason
to exist beyond "a page someone wrote".

**Effort:** M–L. **Impact:** high.

#### C3. Flags

Mem surfaces contradictions, stale knowledge, and claims that need
verification. Folio already has the inputs for a strong version:

| Flag | Folio rule |
| --- | --- |
| Contradiction | Two accepted ADRs with conflicting chosen options; or a doc contradicts a newer ADR |
| Stale | A doc or decision untouched for N months, or a source ticket closed/changed |
| Needs verification | A decision or doc claims completion with no `folio-verify` evidence after the last change |
| Orphan | A session or doc attached to no ticket for N days |
| Drift | A handoff's branch/commit differs from the current checkout |

Surface them in the Inbox ("Needs you") and on the project overview. They are
much more useful than a flat notification feed.

**Effort:** S–M (derived first, no table). **Impact:** high — makes the product
feel intelligent without an LLM.

#### C4. Library, Wiki and export

Mem reads the Library as a wiki: topic pages, entity pages, crystal pages,
`[[wikilinks]]`, and an export of the whole graph as Obsidian-style markdown or
an OKF bundle.

**Folio design.**

- A `Wiki` tab derived from docs, decisions and knowledge — no new store.
  Topic pages are generated groupings; entity pages come from a simple entity
  index over titles/tags.
- `folio export --format md|okf --project <ref>` writes tickets, docs, ADRs,
  knowledge and session summaries as a portable folder with frontmatter and
  links.
- Import the same format back. Export is a snapshot, not a sync target.
- This directly answers lock-in, enables backups, and gives folio's knowledge a
  life outside folio.

**Effort:** M. **Impact:** medium–high — trust and portability.

#### C5. Graph principles, not the ontology

Mem's graph runs on 7 node types and 11 edge types with community detection and
a timeline slider. Folio does not need that model, but it should steal the
**interaction principles**:

- progressive disclosure: counts and clusters first, expand on click;
- a timeline slider to see growth over time;
- artifacts are existing types (a crystal is a doc, a report is a doc), not new
  entities;
- the agent proposes, the human confirms;
- every claim is traceable to a source;
- the agent sees exactly the canvas state the user sees, and its tool calls
  highlight nodes/paths visibly.

Apply this to folio's wayfinder map first (tickets, blockers, decisions), then
to a project knowledge graph of tickets ↔ docs ↔ ADRs.

**Effort:** L (visual), S for the principles. **Impact:** medium.

---

### D. UX patterns

| Pattern | What to take | folio surface |
| --- | --- | --- |
| Universal capture box | Type anything; classify as note, question, URL, file | Global `+` composer; `folio note` |
| Preview before injection | Show exactly what the agent receives | Context preview panel |
| Pinning | Keep important records accessible | Pin tickets/docs/knowledge |
| Importance in ranking | Confirmed/high-importance first | Search + Working Memory |
| Investigate | From a doc to its graph/related work | "Explore" action on docs/ADRs |
| One-real-thing onboarding | Prove one loop before setup | First-run: import one session, distill one decision, recall in a fresh agent |
| Honest status | Good signs and warning signs | `folio doctor` |

---

## 4. What not to borrow

- **The full Super Knowledge Graph ontology.** Seven node types and eleven edge
  types would duplicate folio's domain and blur tickets, docs and decisions.
- **Vector-first search.** FTS5 with a title boost already works for pasted
  errors and exact terms. Add embeddings only after real recall failures.
- **AI Now / a built-in agent.** folio is not an agent; it is the record.
- **The browser extension and the large connector matrix.** Start with Claude Code,
  Codex, DSH and generic MCP. Add a host only when the autonomy contract can be
  honest.
- **Cloud/team billing complexity.** The self-hosted and single-player paths
  come first.
- **Memory as the primary unit.** folio's ticket, plan and ADR are stronger
  units. Knowledge notes are supporting material.
- **Automatic unreviewed synthesis.** Crystals and distilled records must be
  proposed, not silently written.

---

## 5. Mapping to folio's code

| Borrowed idea | Where it lands | Change |
| --- | --- | --- |
| Integration registry | `integrations.json` at repo root, `docs/integrations/` | New files; `folio integrations list`; generate docs/UI |
| Connect prompt | `SKILL.md` on the host, `folio connect` | New CLI command + hosted file |
| Host contract | `docs/integrations/CONTRACT.md` | PR template |
| Normalized hook + queue | `apps/cli/internal/capture`, `packages/folio-core/services/session_service.go` | Update [automatic-capture](automatic-capture.md) |
| Ack states | `folio capture hook`, `capture status` | `enqueued/skipped/rejected` |
| Capture honesty | `integrations.json`, session UI | `thread_save` badge |
| Context bundle | `services/context_service.go`, `adapters/httpapi/context.go`, `folio context` | New endpoint + command |
| Preview | `packages/folio-ui/src/pages/context/` | New page |
| Working Memory | `services/briefing_service.go` | Rule-based job; optional LLM |
| Rules | knowledge/docs tagged `rule` + config | Resolver in context service |
| Behavioral guidance | `apps/cli/guide/behavior.md` | Served by `folio skills get --reference behavior` |
| Typed knowledge | `Entry.Meta` + knowledge fields | `unit_type`, `importance`, `labels` |
| Distillation | `services/distill_service.go`, `folio distill` | Candidates + confirm |
| Evolution edges | `record_relations` collection | New table + as-of search |
| Crystals | docs with `meta.is_crystal` | Distill job + UI review |
| Flags | derived service + Inbox | No table in v1 |
| Wiki + export | `packages/folio-ui/src/pages/wiki/`, `folio export` | Derived views + export |
| Verification loop | `folio doctor`, docs page | New diagnostics + copy |

---

## 6. Sequencing

Tie this to the capture releases rather than starting a parallel track.

| Phase | Borrow | Why |
| --- | --- | --- |
| **With R1 capture** | Registry, connect prompt, normalized observation + acks, honesty badges | Make capture honest and installable before anything else |
| **R2 handoff/join** | Context bundle + preview + Working Memory, behavioral guidance | Make the next session start warm |
| **R2/R3 knowledge** | Typed knowledge, distillation + speaker attribution | Turn captured sessions into the records users keep |
| **R3 memory** | Evolution edges, flags, crystals | Make the decision record alive and auditable |
| **R3/R4 surface** | Wiki, export, graph principles | Portability and a reason to return |
| **R4** | Graph intelligence on the wayfinder map | Only if the earlier layers are used |

Do not start with crystals or the graph. They need captured sessions and typed
records underneath, or they synthesize nothing.

---

## 7. Concrete next files

1. `integrations.json` — registry for `claude-code`, `codex`, `mcp`, `dsh`,
   with the autonomy/capabilities schema above.
2. `docs/integrations/CONTRACT.md` — the host checklist.
3. `SKILL.md` — the universal connect contract, plus `folio connect`.
4. `apps/cli/guide/behavior.md` — the behavioral guidance.
5. Update [automatic-capture](automatic-capture.md) — normalized observation,
   ack states, pre-compaction rule, `thread_save` honesty.
6. `docs/product/context-bundle.md` — the bundle shape and preview surface.
7. `docs/product/distillation.md` — candidate schema, speaker attribution,
   confirm flow, type mapping.

---

## 8. Licensing note

The [community repo](https://github.com/nowledge-co/community) has **no root
LICENSE file** (a raw `/LICENSE` request returns 404), and individual
integration packages may carry different terms. Borrow the *patterns and
schemas* and write folio's own implementation. Before copying any code, README
text or script from a specific package, check that package's license and
attribution requirements.

---

## Appendix A — Autonomy values

| Field | Values | Meaning |
| --- | --- | --- |
| `bootstrap` | `automatic`, `guided`, `manual` | Does session-start context arrive by hook, by instruction, or only on request? |
| `recall` | `automatic`, `guided`, `manual` | Does the agent search prior knowledge proactively? |
| `capture` | `automatic`, `guided`, `manual` | Are sessions recorded by lifecycle wiring, taught, or explicit? |
| `distill` | `automatic`, `guided`, `manual` | Are durable records proposed by background work, taught, or explicit? |
| `thread_save` | `full`, `handoff`, `import`, `none` | What the host can honestly provide |

Rule: if the host only exposes a skill, `bootstrap` is `guided`, not
`automatic`. If it has no transcript parser, `thread_save` is `handoff` or
`none`.

## Appendix B — Hook observation and ack

Stdin, max 16 KiB:

```json
{
  "version": 1,
  "event": "pre_compact",
  "source_app": "claude-code",
  "session_id": "…",
  "project": "/abs/path",
  "transcript_path": "/abs/path",
  "strategy": "current"
}
```

Stdout, exactly one object:

```json
{ "status": "enqueued", "queued": 12 }
```

Other possible responses:

```json
{ "status": "skipped", "reason": "capture disabled" }
{ "status": "rejected", "reason": "missing transcript_path" }
```

Exit 0 for `enqueued`/`skipped`; nonzero for `rejected`. The hook never receives
message bodies, credentials, or the full vendor event. The parser reads the
transcript path and the CLI queue owns persistence.

## Appendix C — Distillation candidate

```json
{
  "kind": "decision",
  "title": "…",
  "body_markdown": "…",
  "source_event_ids": ["…"],
  "attribution": "human-decision",
  "confidence": 0.82,
  "ticket": "oauth-callback",
  "suggested_target": "adr"
}
```

Mapping: decision → ADR; procedure → doc/runbook; learning → knowledge note;
context → ticket note; plan → plan or child tickets; event → journal entry.
Attribution is mandatory: `human-decision`, `agent-suggestion`, or `mixed`.

## Appendix D — Flag rules

| Flag | Trigger | Where it appears |
| --- | --- | --- |
| Contradiction | Conflicting accepted ADRs, or a doc contradicts a newer ADR | Inbox, project overview |
| Stale | Doc/ADR untouched for N days after its ticket closed | Inbox, doc badge |
| Needs verification | Completion claim with no passing `folio-verify` run after the last change | Inbox, ticket header |
| Orphan | Session or doc unattached to a ticket for N days | Inbox |
| Drift | Handoff branch/commit differs from the checkout | Ticket header |
