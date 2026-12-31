---
name: folio-review
description: Review a code change with folio-review. Agent A records its findings, Agent B reviews alone, and the human decides. Use it when the user asks for a code review of your change, or before you hand a change over for a decision.
---

# folio-review

You are Agent A, the agent that wrote the change. Agent B is a separate `claude -p` run that `folio-review` starts. The human makes the decision.

## Rules

1. Only the human runs `folio-review decide`. The guard denies it. Give the user the command.
2. Do not tell the user that a review is accepted unless `folio-review status` exits `0`.
3. Pipe a submission with `--file -`. Do not write it inside the repository: B reads a copy of the repository, and the file would show your findings to B.
4. Do not change the code while a review runs. A change makes the review `stale`, and you must start a new review.
5. If `FOLIO_REVIEW_INNER` is `1`, `folio-review` started you. Do not run `folio-review`.
6. If the command is not found, tell the user that `folio-review` is not installed.

## Run a review

1. Start the review from the root of the repository. The review covers the changes since the merge base of `<ref>` and `HEAD`, with uncommitted files. It runs `folio-verify --base` on the same commit and prints the review id on the first line.

   ```sh
   folio-review start --base <ref> --goal "<one line: what the change does>" [--ticket <id>]
   ```

2. Record each of your own findings. Read the revision from `folio-review status <review> --format json` first.

   ```sh
   folio-review submit <review> --as a --expected-revision <n> --file - <<'EOF'
   {"action":"finding_submitted","payload":{"id":"f1","snapshot":"<snapshot>","category":"correctness","severity":"high","claim":"<what is wrong>","trigger":"<input or state that causes it>","impact":"<what goes wrong>","location":{"file":"<path>","symbol":"<name>","line":0}}}
   EOF
   ```

3. Run B alone. B gets the goal, the diff and the `folio-verify` report. B does not get your findings.

   ```sh
   folio-review discover <review> --as b
   ```

   A run of B has a spending limit: 1.00 US dollars for `discover` and 0.50 for `validate`. If a run stops at the limit, it records nothing. Run the step again with a higher limit, at most 5.50:

   ```sh
   folio-review validate <review> --as b --budget 1.50
   ```

4. Show your findings to B. B gives `confirmed`, `disputed` or `needs_evidence` on each. This step refuses to run before step 3.

   ```sh
   folio-review validate <review> --as b
   ```

5. Read the result and tell the user what is open or disputed.

   ```sh
   folio-review findings <review> [--state open,disputed]
   folio-review status <review>
   ```

   If a note says that the `folio-verify` report is incomplete, tell the user which checks did not run.

6. Give the user the decide command. Do not run it.

   ```sh
   folio-review decide <review> --outcome accept|reject|cancel --reason "<why>"
   ```

   To comment on diff lines, the human adds `--comment` to a reject. It opens the diff in `$EDITOR`, and every comment is sent with the reject at once.

7. After a reject, read the reason and every line comment before you change the code. Address all of them in one pass, then start a new review.

   ```sh
   folio-review comments <review>
   ```

## Submissions

`submit` takes `{"action": ..., "payload": ...}`. Each payload names the current snapshot.

| Action | Payload |
| --- | --- |
| `finding_submitted` | `id`, `snapshot`, `category`, `severity`, `claim`, `trigger`, `impact`, `location` |
| `assessment_submitted` | `finding`, `snapshot`, `stance` (`confirmed`, `disputed`, `needs_evidence`), `rationale` |
| `agent_signed_off` | `snapshot`. Refused while a finding is open. |

`discover` stops after 15 minutes without an answer and `validate` after 10. A step that stops exits `2` and records nothing, so you can run it again.

A stale `--expected-revision` exits `2` and records nothing. Read the status again and submit again. The same submission twice records once.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | The review is accepted. For `submit`, `discover` and `validate`: the step is recorded. |
| `1` | The review is not accepted: it is stale, incomplete, disputed, or waits for the human. |
| `2` | `folio-review` could not run, or it refused the step. Read the error. |

## Not in this version

- `respond`: Agent A cannot answer the findings of B through the model yet. Use `submit` with `assessment_submitted`.
- A finding cannot move to `fixed` yet, because the code change makes the review stale. Start a new review after a fix.
- Decisions are stored in a local file under `.git`. An agent with shell access can write to it.
