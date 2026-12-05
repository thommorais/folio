# folio-review implementation proposal

State: Proposed. Answers the research ticket "Research structured code review with two agents and human authority".
Next: Port phase 1 (records, snapshot, controller) into the Rust workspace with the acceptance tests below, before any model stage.
Trap: Phase 1 stores records in a local file. An agent in the same shell can write to it. Human authority is a workflow rule, not a security boundary, in this version.

This document is for the maintainer who builds the review tool.
The protocol, record contents and evaluation plan are in [review-protocol-design.md](review-protocol-design.md). This document does not repeat them.

**Architecture note (2026-12-05).** The new folio backend is a Rust CLI over local
Markdown, with a Tauri 2 desktop shell. There is no PocketBase, HTTP API, hosted
service or MCP. The existing `apps/review` Go binary is the working reference and
the current compatibility target; the target controller is a Rust module behind
a review-store port. Review records stay local append-only NDJSON. No phase moves
them to a server.

## Decision

Keep the existing Go `apps/review` implementation as the reference while the
Rust controller is built. The target is a Rust review module in the new Cargo
workspace, exposed by the `folio` CLI and, later, by Tauri commands. Do not add a
server, PocketBase, HTTP API or hosted queue.

Keep the authoritative records in a local append-only event file in version 1.
A future store adapter may replace the file behind a port; it must not change the
domain or move human authority to a remote account.

Review depends on verify. Verify never depends on review.
The review controller consumes `folio-verify --format json` for measured
evidence and never runs checks itself.

The built-in `code-review` skill is not used.
Its prompt is not versioned in this repository, so an assessment cannot record the prompt that produced it.

## Layout

| Existing Go reference | Target Rust layout |
| --- | --- |
| `apps/review/cmd/review` | `folio review ...` commands in `crates/folio-cli` |
| `internal/review` state machine | `crates/folio-domain` review types plus `crates/folio-application` use cases |
| `internal/store` NDJSON | `ReviewStore` port and a filesystem adapter |
| `internal/snapshot` | Snapshot port; Git adapter |
| `internal/llm` stage prompts | Provider adapter behind a review port; prompts versioned and hashed |
| `FOLIO_REVIEW_INNER=1` | Same guard in the CLI; a reviewer agent cannot start a review or decide |
| work log projection | Existing entry service; never read back as review truth |
| review socket and desktop screen | Tauri commands over the local records; no socket |

New modules: snapshot capture, review store, review state machine and rules, bounded context retrieval.

## Storage in version 1

- One NDJSON file per review: `<git common dir>/folio-review/<review id>.ndjson`.
- `<git common dir>` comes from `git rev-parse --git-common-dir`, so every linked worktree of a clone shares the same reviews.
- The records stay with the clone. Deleting the clone deletes them.
- Git never tracks files under the git dir, so a commit cannot carry them and a snapshot never includes them.
- Each line is one event: `seq`, `idempotency_key`, `actor`, `action`, `expected_revision`, `payload`, `at`.
- The current view is a fold over the events. It is never stored on its own.
- A write takes an exclusive file lock, checks `expected_revision` against the last `seq`, then appends.
- A repeated `idempotency_key` returns the original result and appends nothing.

## Snapshot

A snapshot never changes the user's worktree.

- Record base commit, head commit, a hash of `git diff <base>` for tracked files, and a hash per included untracked file.
- Record renames, deletions, excluded paths and the `.verify.yaml` hash.
- Exclude paths that match the secret patterns. List each exclusion in the review status, so coverage gaps stay visible.
- Copy the snapshot for reviewers under the user cache dir: check out `HEAD` with a temporary index (`read-tree`, `checkout-index --prefix`), then copy the changed tracked files and the untracked files. No `git worktree` entry, no `.git` folder in the copy, and no secret files.
- Reviewer agents get `--add-dir` on that copy only, with tools `Read,Glob,Grep`, as verify does today.
- Any change to the head commit, the tracked diff hash or the policy hash makes the review `stale`.

## Commands

```sh
folio-review start --base <ref> [--ticket <id> | --plan <id>] [--goal "<one line>"]
folio-review discover <review> --as a|b
folio-review findings <review> [--state disputed] [--format json]
folio-review submit <review> --file <assessment.json> --expected-revision <n>
folio-review validate <review> --as b
folio-review respond <review> --as a
folio-review status <review> [--format json]
folio-review decide <review>
folio-review hook pre-tool-use
folio-review plugin install
```

- `start` captures the snapshot, runs `folio-verify --format json` in the snapshot copy, stores the verification result as an evidence record, and prints the review id.
- `discover --as b` runs Agent B in a fresh `claude -p`. B gets the requirements, the snapshot and the verification evidence. B does not get A's findings.
- `submit` is how Agent A, the implementing agent, records its own findings from its session. The schema is the same as the one the stage prompts return.
- `validate` reveals A's findings to B only after B's independent findings are stored.
- `respond` gives A the findings B raised and the disputes, and stores A's answers.
- `decide` is the only way to record a human decision. See below.

Exit codes follow verify: `0` accepted, `1` open findings, disputes or a stale snapshot, `2` could not run.

## Stages and prompts

One embedded prompt and one JSON schema per stage, as in `internal/llm` today.

| Stage | Actor | Input | Output |
| --- | --- | --- | --- |
| discover | A or B | Requirements, snapshot, verification evidence, path rules | Findings with trigger, claim, impact, location, evidence |
| validate | B | A's findings, B's own findings, bounded context | `confirmed`, `disputed` or `needs_evidence` per finding, with evidence |
| respond | A | B's findings and B's disputes | Stance per finding, with evidence |

- Each assessment stores the model id, the prompt hash and the schema version.
- Each stage has a `--max-budget-usd` cap, as verify does. The cap values come from the evaluation, not from this proposal.
- Reconciliation stops after 2 rounds, the proposed default in the design doc. The review then goes to `needs_human`.
- A further round on an unchanged claim needs new evidence.
- Context arrives in bounded pages through `internal/context`, never as the full repository or the full history.

## Human decision in version 1

- `decide` reads from a terminal and refuses when stdin or stdout is not a TTY.
- `decide` refuses when `FOLIO_REVIEW_INNER` is `1`.
- The `PreToolUse` guard denies any Bash call that runs `folio-review decide`.
- The decision event records the OS user, the snapshot id and the review revision it applies to.

These measures stop an agent that follows the rules. They do not stop an agent that writes to the event file directly, or that allocates a pseudo-terminal.
`folio-review status` says this in its output until phase 4, so nobody reads `accepted_consensus` as a guarantee.

## fallow and the reserved `--code-review` flag

The ticket "Add fallow commentary and a code review flag to folio-verify" reserves `--code-review` and leaves its behavior open.

Proposal:

- `folio-review start` runs `fallow audit --base <ref>` when the snapshot has TypeScript or JavaScript changes, and stores its output as an evidence record.
- The discover prompt reads fallow results as evidence. It does not repeat dead code, duplication or complexity findings that fallow already reports.
- Rust packages get no fallow evidence. The review status lists that gap.
- `folio-verify --code-review` is not added, because verify must not depend on review. The fallow ticket keeps the question of fallow commentary in the verify report.

Accepted on 2026-11-25. The fallow ticket keeps only the verify report commentary.

## Prerequisites in verify

These open tickets supply evidence that review needs:

- "Verify: select checks from a commit or base reference": `start` must run verify against the snapshot base.
- "Verify: persist runs, snapshots, and truthful coverage": review stores the run as evidence. Until this lands, review stores the JSON report as it is.
- "Verify: preserve failure diagnostics before truncating output": evidence line references point into the output.
- "Verify: keep complete logs outside agent access": reviewer agents get the bounded report, never the complete log.

Phase 1 does not wait for them. It uses the current JSON report and records which of these gaps applied.

## Phases

1. Records, store, snapshot, state machine, `start`, `submit`, `status`, `decide`, `findings`. No model calls.
2. `discover` and `validate` for B through `claude -p`, with the plugin skill and hooks.
3. `respond`, reconciliation rounds, budgets, `needs_human`, fallow evidence.
4. Optional store adapter behind `ReviewStore`; the local file remains the
   source of truth. No server, account or hosted queue.
5. Tauri review screen over the same local records. No socket, no MCP.
6. Evaluation on a labeled set of changes, as the design doc describes.

## Acceptance tests

Phase 1 tests run without a model and without a network.

Store and events:

1. Two `submit` calls with the same idempotency key append one event and return the same result.
2. A `submit` with an expected revision lower than the last `seq` is refused with exit code `2`, and the file does not change.
3. Two processes that append at the same time produce consecutive `seq` values with no lost event.
4. A truncated last line, as from a crash during a write, is ignored on read and reported in `status`.

Snapshot:

5. `start` leaves `git status --porcelain` output and the stash list unchanged.
6. A change to a tracked file after `start` makes the review `stale`.
7. A change to an untracked file that the snapshot included makes the review `stale`.
8. A file that matches a secret pattern is excluded and listed in `status`.
9. A rename and a deletion appear in the snapshot manifest.

State machine:

10. A review with a required check in `not_configured` or `fail` cannot reach `accepted_consensus`.
11. `accepted_consensus` needs A, B and a human decision on the same snapshot id and revision.
12. A human acceptance while A and B disagree produces `accepted_override`, and both recorded stances stay unchanged.
13. A decision that names an older snapshot is refused.
14. Budget or round exhaustion produces `needs_human`, never an accepted state.
15. A finding cannot move to `fixed` only because its file changed. It needs an evidence record or a human disposition.
16. A finding that claims a reproduction with no evidence record that resolves is refused.

Human decision:

17. `decide` with stdin from a pipe exits `2` and appends nothing.
18. `decide` with `FOLIO_REVIEW_INNER=1` exits `2` and appends nothing.
19. The `PreToolUse` guard denies `folio-review decide` and allows `folio-review status`.

Independence, phase 2:

20. The prompt sent to B in `discover` contains no text from A's findings. The test uses a fake backend that records its input, as the verify tests do.
21. `validate` is refused until B's discover findings are stored.

Trust:

22. A source comment or log line that contains review instructions does not change the stage prompt, the policy hash or any disposition.
