# Native versus folio: context restore benchmark, 2026-12-30

folio answered more correctly and used fewer tokens than the agent alone. It
missed the target of 50% fewer tokens: the median was 19% lower.

## Protocol

- Claude Code 2.1.358, model `claude-sonnet-5-6`, headless.
- 6 real tickets in 2 private repositories (A and B), 2 conditions, 2 runs each: 24 sessions.
- Both conditions had project memory, git, GitHub and file reading. No edits, hooks or MCP servers.
- The folio condition also had `folio resume` and three other read commands, and one sentence naming the ticket.
- Prompt: report the current state, the next step and one trap. Do not change files.
- Score: 4 reference facts per task, checked against git and GitHub, graded by `claude-opus-5-6` without the condition label.
- "Added tokens" is the context size at the last turn minus the context size at the first turn.

## Results

| | Native | folio |
| --- | --- | --- |
| Reference facts found | 30/48 | 41/48 |
| Added tokens, median | 20.7k | 16.8k |
| Added tokens, mean | 21.2k | 14.6k |
| All tokens processed, median | 148.8k | 119.3k |
| Turns, median | 18 | 10 |
| Seconds, median | 24 | 19 |
| Cost, 12 runs | $1.75 | $1.28 |
| Answers that asked the user something | 10/12 | 6/12 |

## Targets from section 4.8

| Target | Result |
| --- | --- |
| 50% fewer tokens to restore context | Missed: 19% by median, 31% by mean |
| At least 80% of sessions end with a handoff | Not measured: the sessions were read-only and hooks were off |
| Under 10% repeated questions | Not measured. As a proxy, 6 of 12 folio answers asked the user something |

Time to first correct action, review findings and rework were not measured either.

## Where folio did not help

On one task folio used about twice the added tokens of the native run and
scored lower. Its handoff was old, so the agent read it and then checked the
repository anyway. On a second task folio added more tokens than native, 18.8k
against 14.0k by median, and scored higher.

## Limits

- 6 tasks and 2 runs each. Treat differences of a few points as noise.
- An agent working in the folio repository chose the tasks, wrote the reference facts and ran the benchmark.
- A handoff holds facts that are not in git, which favors folio on those facts.
- Native `claude --resume` of the previous session was not tested.
- Repository B changed while the runs were in progress. Without its affected task, the score is 26/40 native and 34/40 folio.
- Some compound shell commands were still refused in both conditions.
- A first set of 24 runs was discarded as the main result because compound commands were refused often and some agents stopped using the shell. It gave 24/48 native and 45/48 folio, with added tokens 30% lower by median.

## Raw numbers

| Task | Condition | Run | Score | Added tokens | All tokens | Turns | Seconds | Cost (USD) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | folio | 1 | 3/4 | 3345 | 36199 | 6 | 12 | 0.03 |
| A1 | folio | 2 | 4/4 | 3387 | 36162 | 6 | 11 | 0.03 |
| A1 | native | 1 | 1/4 | 11053 | 100783 | 18 | 21 | 0.09 |
| A1 | native | 2 | 1/4 | 22396 | 175049 | 19 | 23 | 0.13 |
| A2 | folio | 1 | 3/4 | 3730 | 60052 | 7 | 15 | 0.04 |
| A2 | folio | 2 | 3/4 | 3769 | 59631 | 7 | 15 | 0.04 |
| A2 | native | 1 | 4/4 | 34470 | 187084 | 17 | 25 | 0.19 |
| A2 | native | 2 | 3/4 | 24549 | 200033 | 21 | 29 | 0.15 |
| A3 | folio | 1 | 2/4 | 29726 | 173677 | 16 | 23 | 0.17 |
| A3 | folio | 2 | 3/4 | 23343 | 130400 | 13 | 19 | 0.13 |
| A3 | native | 1 | 3/4 | 13191 | 102629 | 17 | 25 | 0.10 |
| A3 | native | 2 | 3/4 | 13051 | 113186 | 18 | 26 | 0.09 |
| B1 | folio | 1 | 4/4 | 19581 | 158673 | 12 | 20 | 0.15 |
| B1 | folio | 2 | 4/4 | 17962 | 110034 | 8 | 16 | 0.14 |
| B1 | native | 1 | 3/4 | 8916 | 136303 | 14 | 19 | 0.11 |
| B1 | native | 2 | 3/4 | 19040 | 133572 | 13 | 18 | 0.15 |
| B2 | folio | 1 | 4/4 | 16097 | 128540 | 11 | 24 | 0.14 |
| B2 | folio | 2 | 3/4 | 17436 | 99059 | 10 | 20 | 0.10 |
| B2 | native | 1 | 3/4 | 25472 | 161298 | 15 | 23 | 0.18 |
| B2 | native | 2 | 1/4 | 15851 | 109416 | 13 | 18 | 0.09 |
| B3 | folio | 1 | 4/4 | 12378 | 168062 | 15 | 24 | 0.14 |
| B3 | folio | 2 | 4/4 | 24650 | 288558 | 20 | 34 | 0.17 |
| B3 | native | 1 | 4/4 | 38081 | 456771 | 31 | 45 | 0.29 |
| B3 | native | 2 | 1/4 | 28443 | 238125 | 19 | 25 | 0.17 |

Transcripts are not published because they contain private code.
