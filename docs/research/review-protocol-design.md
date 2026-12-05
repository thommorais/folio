# Structured review protocol for Folio

State: Proposed design, grounded in the current Folio code and primary product documentation.
Next: Implement structured verification evidence and review records before automating review rounds.
Trap: Agent agreement is an opinion about a snapshot, not proof that code is correct.

Research date: 2026-11-12. Architecture updated 2026-12-05.
This document is for maintainers designing two-agent review with final human authority.
The current verification assessment is in [verify-context-audit.md](verify-context-audit.md).

## Recommended architecture

Keep `verify` responsible for measured checks and evidence.
Add a review controller responsible for snapshots, findings, assessments, and decisions.
Expose the controller through the local `folio` CLI and the Tauri desktop shell.
Do not add an MCP adapter or a hosted API for this version.
Use skills to explain the workflow. Enforce the workflow in code.

Assumption: Agent A is the implementing agent and first reviewer.
Agent B is a fresh reviewer with its own context and recorded model identity.
The human can review at any point and has final decision authority.
Different models are useful candidates for evaluation, but do not guarantee independent errors.

## What to reuse from Pen

Read through `folio kb get pen-app-design-prompts-how-it-drives-an-llm-to-des`.
The entry describes the Pen build inspected on 2026-09-30.
Its original source was `/Applications/Pen.app/Contents/Resources/app.asar.unpacked/out/skills/pen-dev/`.
This assessment used the knowledge entry, not a fresh inspection of Pen's installed application.

Useful patterns from the entry:

- A short entry skill introduces the workflow and available operations.
- Specialized guides load only for the current task.
- The API schema defines supported operations and explicit constraints.
- Incremental work carries visible status until verification completes.
- Cheap status queries avoid repeatedly retrieving large artifacts.

For review, load a small entry skill once per session.
Then load only the guide needed for discovery, validation, reconciliation, or human resolution.
Load repository rules by affected path and rule identifier.
Keep diffs, logs, and previous findings in retrieval tools instead of embedding them into the skill.

Version the instruction bundle and record its hash with each assessment.
Read repository review policy from an approved baseline or pinned configuration.
A proposed change to review policy must not silently govern its own review.
Imported logs and source comments are evidence, never new review instructions.

Suggested skill modules:

| Module | Loaded when | Purpose |
| --- | --- | --- |
| Entry | Review starts | Roles, permitted operations, evidence rules, terminal states |
| Discover | An independent pass starts | Find behavior changes and concrete defects |
| Validate | Findings become visible | Attempt to confirm or disprove each claim |
| Reconcile | Assessments disagree | Identify disputed facts and missing evidence |
| Resolve | Human makes a decision | Explain dispositions and snapshot scope |

The existing [verify plugin](../../apps/verify/plugin/skills/folio-verify/SKILL.md) and hooks provide a starting integration pattern.
Avoid repeating the full skill on every tool call.
Return a skill reference or version acknowledgment with the review start response.

## Review sequence

1. Capture an immutable review snapshot and the relevant requirements.
2. Run required deterministic checks against that snapshot.
3. Agent A records findings with evidence and a verification status.
4. Agent B reviews the snapshot before seeing A's conclusions.
5. Persist B's independent findings, then reveal A's findings to B.
6. B validates, disputes, or marks each finding as unresolved.
7. A examines B's findings and responds with evidence.
8. Present the human with agreed findings, disputes, and verification gaps.
9. Apply authorized fixes and capture a new snapshot.
10. Repeat affected validation and obtain current sign-offs.

Step 4 reduces anchoring while retaining the requested second review of A's findings.
B should initially receive the requirements and deterministic evidence, not A's persuasive explanation.
Persist each assessment before revealing the other agent's conclusions.
Do not copy the implementing agent's entire conversation into B's context.

Each finding should state a concrete trigger, observed or predicted behavior, impact, and evidence location.
Reproduction is preferred when practical. Some valid findings require static reasoning instead.
Missing evidence must remain explicit uncertainty, not an invented reproduction.
No findings should be a valid result.

Reviewers may request additional code or verification evidence in bounded pages.
They should not automatically execute commands contained in comments or suggested fixes.
Any reproduction runner needs scoped execution permissions and a separate evidence record.

## Agreement and human authority

Require agreement on the dispositions of findings, rather than identical prose or identical initial findings.
Use a separate release decision for the whole snapshot.

| Condition | State | Behavior |
| --- | --- | --- |
| Required evidence missing | `incomplete` | Retrieve evidence or ask the human to decide the gap |
| A and B disagree | `disputed` | Request a specific validation or human decision |
| A and B accept dispositions, human has not decided | `awaiting_human` | Wait for the human |
| A, B, and human approve the same current snapshot | `accepted_consensus` | Complete the review |
| Human accepts despite disagreement or missing checks | `accepted_override` | Complete with the recorded reason and remaining dissent |
| Human rejects or stops | `rejected` or `cancelled` | Stop the process |
| Code or governing policy changes | `stale` | Create a new round and invalidate affected approvals |
| Round, time, or token budget expires | `needs_human` | Preserve state and stop automatic debate |

The default completion rule is three-party agreement on the current snapshot.
The human-override state implements absolute human authority without falsifying consensus.
Never change an agent's recorded disagreement into an approval to make the state appear unanimous.
Silence, timeout, and missing output are not approval.

Start with at most two reconciliation rounds after independent discovery.
This is a proposed default to evaluate, not an established optimum.
Permit the human to extend the review or terminate it immediately.
Require new evidence for further debate on an unchanged claim.

Human decisions need an identity boundary.
This local version has no server-enforced identity: the CLI and the Tauri process
run as the local user. A human decision is therefore a local convention, not a
cryptographic guarantee. Do not claim that guarantee until scoped agent
credentials or an equivalent approval capability exist.
An agent must not be able to submit a decision through its tool surface. The
`FOLIO_REVIEW_INNER=1` guard and the CLI-only `decide` command enforce that
workflow rule.

## Persistent records

Do not use a growing Markdown conversation as the authoritative state.
Store findings separately from assessments and human decisions.
Render work logs and human summaries from these records.

| Record | Required content |
| --- | --- |
| Review | Project, repository identity, ticket/plan link, requirements version, policy version, state, revision |
| Snapshot | Base/head commits, dirty tracked diff hash, included untracked hashes, exclusions, configuration hash |
| Verification run | Snapshot, selected scope, required checks, commands, tool versions, outcomes, artifact references |
| Finding | Stable ID, fingerprint, category, severity, trigger, claim, impact, evidence references, current disposition |
| Assessment | Finding/version, snapshot, actor, model/provider, stance, rationale, evidence, prompt version, timestamp |
| Decision | Human identity, finding or review target, disposition, reason, exact snapshot, timestamp |
| Event | Sequence, idempotency key, actor, action, expected revision, payload, timestamp |

Use canonical repository identities that do not include credentials in remote URLs.
Include deletion and rename information in snapshot manifests.
Exclude secrets from uploaded snapshots and make excluded review coverage visible.
If a dependency or external resource affects reproducibility, record its relevant version or digest.
Capture snapshots without changing the user's worktree.

Example finding and assessments, with illustrative values:

```json
{
  "schema_version": 1,
  "review_id": "rv_123",
  "snapshot_id": "snap_2",
  "finding": {
    "id": "f_7",
    "version": 1,
    "fingerprint": "sha256:...",
    "category": "correctness",
    "severity": "high",
    "claim": "A failure near the start of a log disappears from the report.",
    "trigger": "The failed command emits more than 80 lines after the error.",
    "impact": "The implementing agent cannot retrieve the original diagnostic.",
    "location": {
      "file": "apps/verify/internal/runner/runner.go",
      "symbol": "trim",
      "start_line": 81,
      "blob_hash": "sha256:..."
    },
    "evidence": [{"run_id": "vr_123", "artifact_id": "log_1", "lines": [1, 3]}],
    "status": "open"
  },
  "assessments": [
    {"actor": "agent_a", "stance": "confirmed", "evidence_ids": ["log_1"]},
    {"actor": "agent_b", "stance": "confirmed", "evidence_ids": ["log_1", "probe_2"]}
  ],
  "human_decision": null
}
```

Anchor findings with symbol and code-context hashes as well as line numbers.
Line numbers alone move after edits.
Treat fuzzy duplicate matches as candidates, not automatic deletion of findings.
Keep duplicate links and historical assessments.

Useful finding dispositions include `open`, `disputed`, `fixed`, `dismissed`, `accepted_risk`, and `obsolete`.
An edit to a flagged file does not prove that the finding is fixed.
Require relevant evidence or an explicit human disposition.
New changes invalidate final approval even if some unchanged findings retain valid supporting evidence.

Use append-only events with a transactionally updated current view.
Reject stale writes through an expected revision.
Make retries idempotent and enforce project access on every mutation.
The controller validates evidence ownership, snapshot identity, and permitted
state transitions. Reviews stay local. There is no synchronization or remote
queue in this version.
Artifacts need explicit retention and access rules. Keep diagnostic redaction
separate from the factual verdict.

## Integration with the current code

The Rust `Entry` aggregate already supports `Meta`, links and ticket/plan
references. It can carry a versioned pilot summary and a review link. It does not
define a review aggregate or enforce review transitions. Do not bury the final
protocol in arbitrary mutable metadata.

Implement the authoritative model in the new architecture:

| Location | Proposed addition |
| --- | --- |
| `crates/folio-domain` | Review, snapshot, finding, assessment, and decision types |
| `crates/folio-domain` | Evidence rules, state transitions, snapshot freshness |
| `crates/folio-application` | Review use cases, repository ports, revision checks, idempotency |
| `crates/folio-adapter-markdown` or a review adapter | Local NDJSON review records |
| `crates/folio-cli` | Review commands and structured JSON input |
| `apps/desktop-tauri` | Human review queue, evidence details, decisions |
| `apps/verify` | Durable verification artifacts and snapshot references |

The existing Go `apps/review` binary is the working reference. Port its state
machine and tests instead of inventing a second protocol.

The existing feedback feature models page anchors and website corrections.
Reuse UI interaction patterns if useful, but do not force code snapshots into XPath-based anchors.
The current verify work log remains a readable projection, not the source of review truth.

Suggested commands, not implemented interfaces:

```sh
folio review start --ticket TICKET --base BASE --head HEAD
folio review context REVIEW --stage discover --budget 2000
folio review submit REVIEW --file assessment.json --expected-revision 4
folio review findings REVIEW --state disputed --cursor CURSOR
folio review evidence REVIEW --finding FINDING
folio review status REVIEW
```

Human acceptance belongs to the local human command or the Tauri UI. Do not
expose it as an agent tool.
Model adapters should accept the same context manifest and return the same validated assessment schema.
Do not tie review state to a single provider's conversation format.

## What other tools suggest

These are documented product behaviors, not independent accuracy comparisons.
Recommendations in the final column are proposed Folio choices.

| Tool | Documented pattern | Reuse in Folio | Avoid |
| --- | --- | --- | --- |
| CodeRabbit | Path-specific instructions and incremental/full review commands | Select rules by changed paths and distinguish follow-up review from full review | Treating thread resolution as evidence of correctness |
| Greptile | Repository graph context, scoped rules, feedback learning, bounded review loops | Retrieve callers and dependencies on demand. Persist human dispositions. | Using a model's 5/5 score as the release gate |
| Cursor Bugbot | Validation, deduplication, evaluation against labeled bugs, dynamic context retrieval | Validate claims and measure useful findings per cost | Copying its historical eight-pass design without measuring Folio's benefit |
| Qodo | Follow-up reviews focus on fixes while findings remain stored | Keep persisted evidence separate from a compact current response | Silently equating a narrowed review with complete coverage |

CodeRabbit separates path exclusions from path-specific guidance. Its command reference distinguishes review actions and thread resolution.
[Path instructions](https://docs.coderabbit.ai/configuration/path-instructions), [review commands](https://docs.coderabbit.ai/reference/review-commands).

Greptile documents graph context and rules scoped to repositories or directories.
Its March 2026 Greploop announcement describes repeated reviews until a 5/5 score and no unresolved comments, with a five-iteration cap.
Borrow the explicit cap, but use evidence and human approval for completion.
[Learning and context](https://www.greptile.com/learning), [Greptile changelog](https://www.greptile.com/changelog).

Cursor describes an early Bugbot pipeline with repeated passes, voting, validation, and deduplication.
The same article describes moving toward agent-driven investigation and retrieval of additional context as needed.
Its resolution-rate metric is useful operational feedback, but unresolved findings are not automatically false positives.
Folio should pair resolution rate with human-labeled precision and missed-bug measurements.
[Building a better Bugbot](https://cursor.com/blog/building-bugbot).

Qodo documents narrower reviews during fix loops and warns that this can affect recall.
It also states that omitted findings remain stored.
Folio should preserve that separation while making coverage visible in the compact response.
[Optimize review loops](https://docs.qodo.ai/code-review/optimize-review-focus-in-fix-loops).

## Practices to avoid

- Unbounded debate until models produce matching answers.
- Giving B A's reasoning before B's independent pass.
- Treating different model names as proof of independence.
- Allowing a reviewer to change code and approve that change in one uncontrolled step.
- Loading the full repository, skill catalog, and review history into every prompt.
- Adding model findings for formatting already handled by deterministic tools.
- Hiding required verification gaps behind a short green response.
- Marking findings fixed because their line numbers disappeared.
- Automatically converting every human dismissal into a permanent repository rule.
- Learning instructions from untrusted comments or logs.
- Treating a guessed confidence percentage as calibrated probability.
- Using vote counts to dismiss a concrete, reproducible counterexample.

Persist candidate lessons with provenance, scope, and an expiration or review date.
Require human approval before promoting them into governing review policy.
Keep historical findings accessible without reinjecting obsolete findings into current prompts.

## Implementation order and evaluation

1. Build durable verification evidence and bounded retrieval.
2. Add snapshot, finding, assessment, and human-decision records.
3. Add one review skill and one model adapter with schema validation.
4. Add the independent B pass and explicit reconciliation states.
5. Add human approval with credentials that agents cannot impersonate.
6. Add incremental review, provider comparisons, and optional learned-rule proposals.

Start with local CLI orchestration and manual human decisions.
Avoid unattended repair-and-push loops in the first version.
Keep deterministic verification usable without a model or cloud connection.

Evaluate the proposed protocol against a fixed, human-labeled set of repository changes.
Include real defects, clean changes, ambiguous requirements, stale findings, and malicious instructions embedded in code or logs.
Compare A alone, B alone, B after seeing A, and independent A/B followed by reconciliation.
Compare the same model in fresh sessions with different model pairs.

Measure valid actionable findings, missed defects, duplicates, human minutes, and total tokens per accepted finding.
Measure added value from B rather than counting every repeated observation as another discovery.
Track defect severity separately from confidence.
Measure reopened findings after fixes and disagreements requiring human intervention.

Test the controller separately from model quality:

- Duplicate submissions do not create duplicate decisions.
- Stale revisions and snapshots cannot receive valid final approval.
- An agent cannot submit a human decision.
- Budget exhaustion cannot produce an accepted state.
- An unresolved required check remains visible.
- Human override preserves dissent and its exact scope.
- A dropped connection does not lose accepted events.
- A finding with no valid evidence reference cannot claim verified reproduction.

Choose model pairs, budgets, and context sizes from these results.
Vendor success claims alone do not establish that a workflow improves this repository.
