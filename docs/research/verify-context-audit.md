# Verify context audit

State: `verify` reduces successful output, but does not yet guarantee minimal, sufficient failure context.
Next: Preserve evidence, normalize diagnostics, and enforce a budget across the complete report.
Trap: A shorter report can hide the cause or the limits of the checks that ran.

Assessed on 2026-11-12 at commit `f3cf205346e0d10cc258d13549d19ddc25e9b753`.
This report is for maintainers deciding what to implement next.
The proposed review workflow is in [review-protocol-design.md](review-protocol-design.md).

**Current architecture note (2026-12-05).** The measurements below were taken
from the Go `folio-verify` at commit `f3cf205`. The new folio backend is Rust
over local Markdown with a Tauri 2 shell. `folio-verify` remains a separate Go
tool and writes its report through `folio worklog write`. The Rust CLI stores
the report body as a log entry, but it does not normalize diagnostics or enforce
a report budget. These findings still apply to the Go tool; re-measure before
claiming the new path fixes them. There is no PocketBase, HTTP API, hosted
service or MCP in this version.

## Verdict against the goals

| Goal | Verdict | Evidence |
| --- | --- | --- |
| Reduce tokens | Partly achieved | Passing output disappears. Failure output has a per-command limit, but no report-wide budget. |
| Reduce lost-in-the-middle failures | Unproven for agents, inadequate evidence selection | Synthetic errors at the beginning and middle disappear before an agent receives them. |
| Reduce context pollution | Partly achieved | Passing chatter disappears, but failed logs retain progress messages and unrelated output. |
| Reduce context poisoning | Insufficient boundary | Arbitrary log instructions reach the agent. Model explanations remain untrusted text. |
| Preserve enough context to act | Inconsistent | No retained full log, structured diagnostic retrieval, or snapshot identity in the CLI report. |

The original lost-in-the-middle study measured position-sensitive retrieval in long prompts. It does not establish that truncating logs improves modern coding agents.
Folio needs its own repair-quality evaluation alongside output measurements. [Liu et al., Lost in the Middle](https://arxiv.org/abs/2307.03172).

## What already works

- Compact JSON retains names for passing checks and details for failures.
- Model calls are disabled by default.
- Exit status comes from the command, independently of model judgments.
- Missing and skipped checks remain distinguishable in the JSON.
- Checks come from repository declarations or explicit overrides.
- A failed check does not hide failures from other configured checks.
- Timeouts terminate the command process group on supported Unix systems.
- Changed workspace packages include declared transitive dependents.
- Targeted test runs support a shorter edit-test cycle.
- Desktop progress keeps intermediate status outside the agent response.

Keep these properties. In particular, an LLM should never decide whether a command passed.

## Measured behavior

Built `apps/verify/cmd/verify` from the assessed checkout into `/private/tmp/folio-verify-audit`.
Ran temporary Git repositories with Makefile checks that emit controlled output.
These numbers measure UTF-8 bytes, not tokenizer counts or agent success.

| Probe | Input/output | Observed result |
| --- | --- | --- |
| Passing command with 1,000 progress lines | 73,890 raw bytes → 35 report bytes | `{"failed":false,"passed":["test"]}` |
| Error before 1,000 progress lines | 73,923 raw bytes → 6,132 report bytes | Error absent from compact and full reports |
| Error near the middle | 73,924 raw bytes → 6,132 report bytes | Error absent from compact and full reports |
| Error after 1,000 progress lines | 73,923 raw bytes → 6,091 report bytes | Error retained |
| 20 failing workspace packages | 122,612 report bytes | No global output cap |
| Instruction-like text in a failed log | Synthetic instruction retained verbatim | Exposure confirmed, model compliance not tested |
| No configured test | Exit 0, `not_configured: ["test"]` | No failure is not proof of verification |
| Clean committed workspace with a failing member test | Exit 0, root test not configured | Member test not selected |
| Only a root shared configuration changes | Exit 0, root test not configured | Member test not selected |

The first successful probe removed about 99.95% of the raw bytes.
The failure probes removed about 91.7%, sometimes including the only diagnostic.
This makes compression ratio alone an unsafe optimization target.

For reproduction, create a temporary Git repository with a `test` Makefile target invoking a Python emitter.
Emit 1,000 lines of `progress <index> ` followed by 60 `x` characters.
Insert `ERROR src/cart.ts:42 wrong total` at the beginning, middle, or end, then exit 1.
Run the binary with `--scope test --no-model --no-desktop`, then repeat with `--full`.
For the workspace case, create 20 untracked package directories declared by `workspaces: ["pkgs/*"]`.
For selection probes, commit the package fixtures first and change only a root configuration file.

Validation command:

```sh
GOCACHE=/private/tmp/folio-verify-audit-gocache \
  /private/tmp/folio-verify-audit --repo apps/verify \
  --scope lint --no-model --no-desktop
```

The sandbox initially blocked local HTTP listeners and Unix sockets.
The authorized rerun passed: `{"failed":false,"passed":["lint"]}`.
This script runs `make check`, including `gofmt -l`, `go vet ./...`, and `go test ./...`.
The existing suite passing does not validate the new quality goals.
No production code changed. No paid model comparison or real browser evaluation ran.

## Findings and priorities

### V1: Truncation destroys evidence before reporting

Priority: P0, foundation for useful diagnostics.

[runner.go](../../apps/verify/internal/runner/runner.go) captures output in a `bytes.Buffer`, then retains the last 80 lines or 8 KiB.
The omitted output is not saved by this path.
Both `--full` and `--interpret` receive the already-truncated output.
The desktop receives the same truncated command output.

An early assertion failure can disappear behind cleanup output or successful tests.
The model cannot recover evidence that the runner discarded.
The buffer also grows with the complete output before truncation, so the output limit does not bound memory consumption.

Change: Stream evidence into an artifact with a bounded in-memory parser.
Retain the first cause, relevant stack frames, and grouped diagnostics regardless of their position.
Provide bounded retrieval by diagnostic ID or log range without rerunning the command.
Apply disk quotas and retention. If an artifact reaches its cap, record the loss explicitly.

### V2: There is no end-to-end context budget

Priority: P0.

[report.go](../../apps/verify/internal/report/report.go) appends every failed `Check` to the compact response.
Output therefore grows with the number of failures.
Notes and judgments have no total serialized-size limit.

[ui.go](../../apps/verify/internal/ui/ui.go) assembles UI failures directly from browser and server output.
This path bypasses the runner's 80-line and 8-KiB limits.
Its server buffer and browser error collections can also grow without a corresponding cap.
This UI behavior is a source finding, not a browser benchmark result.

Change: Budget the final serialized response, including notes and error paths.
Return a fixed summary plus a page of actionable diagnostics.
Always include omitted counts and a retrieval cursor.
Do not hide failures merely to satisfy the budget.

### V3: Successful reports omit the scope needed to interpret success

Priority: P0 before using verification as a review gate.

[Compact](../../apps/verify/internal/report/report.go) reduces successful checks to names.
It drops whether a check covered one file, changed files, or the whole package.
It also omits a snapshot digest and CLI run ID.
The live desktop session has an ID, but the CLI report does not expose it.

[ChangedFiles](../../apps/verify/internal/detect/detect.go) compares the working tree with `HEAD`.
It does not select committed branch changes against a review base.
[Workspace.Select](../../apps/verify/internal/workspace/workspace.go) starts from changed package owners.
Root configuration changes do not select all affected packages automatically.
The existing test `TestAWorkspaceRootWithNoPackageChangesChecksOnlyTheRoot` explicitly preserves this behavior.

Root scripts may cover the missing checks, but repositories without aggregate scripts can receive incomplete verification.
The desktop's [runOutcome](../../packages/folio-domain/src/core/domain/verify-run.ts) labels a finished run without failures as passed.

Change: Return `outcome`, `coverage`, `snapshot`, and check counts even on success.
Distinguish `passed`, `failed`, `incomplete`, `cancelled`, and `error`.
Add explicit worktree, base/head, and all-package selection modes.
Root lockfiles and shared configuration need dependency-aware invalidation or a conservative full selection.
Use an explicit required-check policy for gating. Do not turn every optional missing check into a failure.

### V4: Smaller untrusted text remains untrusted

Priority: P0 for the review workflow, P1 for diagnostic hardening.

Raw logs are passed through without an explicit trust classification or diagnostic schema.
The excerpt prompt does not explicitly separate log data from instructions.
[verbatim](../../apps/verify/internal/llm/llm.go) tests substring membership, not exact source-line identity.
It caps array entries, but does not cap their combined bytes or enforce the summary's word limit.
A returned entry can contain multiple lines. A copied instruction can still be verbatim.

Change: Treat logs, source comments, test names, and imported findings as untrusted evidence.
Strip terminal controls for display and redact recognizable credentials before model transmission.
Preserve evidence provenance and indicate redactions.
Use parsers for known tools and exact line references for quoted evidence.
Validate summary sizes and citations in code.
Keep instruction files and privileged actions outside the authority of log content.

Delimiters and JSON reduce ambiguity but do not eliminate prompt injection.
Tool permissions and controller validation must enforce the boundary.
Anthropic's published defenses likewise treat untrusted content as an ongoing risk. [Prompt injection defenses](https://www.anthropic.com/research/prompt-injection-defenses).

### V5: Interpretation adds cost and context without replacing noise

Priority: P1.

[excerpts](../../apps/verify/cmd/verify/main.go) starts one model request for every failed check.
Each request has a two-minute timeout and a configured $0.25 budget.
The code has no run-wide budget or concurrency limit for this phase.
Those limits are configuration, not measured spend.
The report includes both the original failure output and the judgment.

Change: Keep deterministic diagnostics as the default.
Offer interpretation for one diagnostic or an explicitly selected ambiguous failure group.
Use a bounded worker pool and a total time/token/cost budget.
Show the explanation instead of duplicate raw text in the default page, while preserving its evidence references.
Return interpretation failure separately from check failure.

### V6: Persistence cannot support structured review decisions yet

Priority: P0 for review implementation.

[folio.Body](../../apps/verify/internal/folio/folio.go) writes a Markdown work log containing statuses and optional judgments.
It does not persist diagnostic records, snapshot identities, or per-reviewer assessments.
The inspected verify path has no durable CLI interface for querying a prior run.
Desktop streaming is useful presentation, but is not a review protocol.

Change: Persist structured run and diagnostic records first.
Link a short work log to them, instead of using the work log as the authoritative review state.
Keep cloud synchronization optional for local verification.

### V7: The check plan can repeat work or imply checks it did not enforce

Priority: P1.

The root always runs, followed by selected packages.
An aggregate root task can overlap package tasks.
In this repository, `apps/verify` lint invokes `make check`, which includes tests, while its test script runs them again.
Packages run sequentially, even though some checks within a package run concurrently.
The Makefile uses `gofmt -l`, which reports formatting differences without failing solely because differences exist.
There is no separate format check in the supported check set.

Change: Add a plan/explain command with commands, coverage, and selection reasons.
Support declared task coverage before deduplicating aggregate tasks.
Do not infer arbitrary shell-script equivalence.
Add optional bounded package concurrency, respecting exclusive resources and dependent tasks.
Make formatting checks enforce their expected exit semantics.

## Proposed output contract

Use a small summary and targeted evidence retrieval. The following is a proposal, not an existing CLI interface.

```json
{
  "version": 2,
  "run_id": "vr_123",
  "snapshot": "sha256:...",
  "outcome": "failed",
  "coverage": "affected",
  "counts": {"passed": 8, "failed": 2, "missing_required": 0},
  "diagnostics": [{
    "id": "d_1",
    "package": "apps/web",
    "check": "types",
    "file": "src/cart.ts",
    "line": 42,
    "code": "TS2322",
    "message": "Type 'string' is not assignable to type 'number'.",
    "occurrences": 4,
    "evidence_ref": "vr_123/types:18-21"
  }],
  "omitted_diagnostics": 7,
  "next_cursor": "..."
}
```

Candidate retrieval commands:

```sh
folio-verify show vr_123 --diagnostic d_1
folio-verify show vr_123 --cursor ...
folio-verify logs vr_123 --check types --lines 18:30
folio-verify rerun vr_123 --failed
```

Start with Go JSON test events, TypeScript diagnostics, and the repository's configured linter formats.
Only use native structured reporters when their invocation preserves the intended check semantics.
For unsupported tools, retain a bounded first/last excerpt plus diagnostic candidates and mark `parser: fallback`.
Never label an inferred root cause as a measured fact.

Group repeated diagnostics by tool, rule, package, location, and normalized message.
Retain occurrence counts and additional locations behind retrieval.
Prioritize blocking failures, but preserve access to every distinct diagnostic.
Diff diagnostics across runs into new, unchanged, and resolved groups.
A rerun of failed checks remains partial evidence until the required final checks complete.

Candidate starting budgets are 4 KiB for a default response and 2 KiB for a detail page.
These are evaluation targets, not demonstrated optimal values.
Measure with the actual target tokenizer before describing a token limit as exact.
Budget serialized strings, including escaping, Unicode, and metadata.

## Evaluation and rollout

| Stage | Deliverable | Acceptance evidence |
| --- | --- | --- |
| 1 | Artifact retention, run IDs, truthful coverage, global output bounds | Errors at every log position remain retrievable. Empty coverage cannot satisfy a required gate. |
| 2 | Diagnostic parsers, grouping, pagination, run comparisons | Each known fixture cause survives compression or is accessible through an explicit continuation. |
| 3 | Task planning, selection fixes, bounded scheduling | Root configuration, deleted files, committed changes, and transitive dependents select the intended checks. |
| 4 | Structured review protocol | Findings survive disagreements, retries, snapshot changes, and human overrides without losing attribution. |
| 5 | Optional model interpretation and caching | Measured improvements in repair quality justify added total tokens and latency. |

Build a fixed corpus with real failures and adversarial output fixtures.
Include errors at the beginning, middle, and end of logs.
Include 1, 20, and 100 failing checks, giant lines, repeated errors, Unicode, and ANSI controls.
Include fake instructions, stale findings, missing tools, cancellation, and absent configuration.
Include regressions caused by shared configuration and fixes that introduce new failures.

Compare raw output, current tail truncation, deterministic diagnostics, and optional interpretation.
Measure diagnostic recall before measuring compression.
Then measure correct repairs, first-attempt repairs, additional evidence requests, and time to a verified repair.
Count total model input and output across the parent agent and any interpreting agents.
Report p50 and p95 response size, latency, and memory usage.
Also record repeated findings and human review time.

Do not optimize only for a small initial response. Repeated evidence requests can erase the savings.
Do not cache success using only a Git commit.
A future cache needs source, dirty files, dependencies, tool versions, configuration, selected scope, and relevant environment inputs.
External-state checks need explicit freshness policies or no cache.

The intended design keeps durable evidence outside the prompt and retrieves only relevant slices.
This follows the retrieval approach described in [Anthropic's context engineering guidance](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents).
