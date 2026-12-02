# folio interviews

A grilling ticket (`--wayfinder grilling`) runs as an interview hosted in folio:
the agent posts rounds from the CLI, the user answers on a page, and `finish`
resolves the ticket. The method (frontier per round, durable gates, no filler)
is /grilling and /domain-modeling. This file is the folio mechanics. Every verb
takes the ticket's id, or its slug with a project selected, and acts on the
ticket's active interview. `folio grill` is an alias.

```bash
folio interview start <ticket>    # first line is the page link; resumes an active interview
folio interview show <ticket>     # topic, round, open questions, handled, agent status, link
folio interview pending <ticket>  # Sends past handled, one JSON line each, never blocks
folio interview patch <ticket>    # JSON on stdin: next round, answers, replies, handled
folio interview finish <ticket> "<answer>" --doc -
folio interview list <ticket>     # active and earlier interviews
```

## Turn loop

The agent never waits on the CLI. Every round is also a chat turn.

1. `start`, then `patch` round 1: one to three independent questions. Print the link and end the turn.
2. The user answers on the page, presses Send, and says in the chat that they are done.
3. Run `pending`. If it prints `nothing sent since handled N`, say so and stop; never invent answers. Each line is the user's own input: act on it without asking to confirm.
4. Send one `patch` with everything: the effect of every action, the next round, and `{"agent":{"handled":<last seq read>}}`. The page clears its "sent" state from `handled`, so the round and `handled` go in the same patch.

To resume, run `show`, then `pending`, and apply all pending Sends in one patch whose `handled` is the last seq.

## Handling a Send

A Send is `{seq, at, actions[]}`. Apply each question's actions in this order:

- `answer`: set `status: "answered"` and copy `answer` from the action (`kind` accept, option or text, with `option` or `text`).
  `patch` refuses (exit 4) an answer that is not the one the user last sent for that question.
- `defer`: `status: "deferred"`. `reopen`: `status: "reopened"` and `answer: null`.
- `explore`: set `explore.rows`, one row per option as `{"option":"a","pros":[...],"cons":[...]}`, 2 to 4 pros and 2 to 4 cons each, every item at most 200 characters.
- `thread`: append `{"who":"user","text":...,"at":<the Send's at>}`, then your reply `{"who":"agent","text":...}`. A thread message is a reply, not an answer.
- `finish`: see Finishing, after the other actions.

An answer that changes the recommendation of a question still open gets a new `rec` and `"updated":true` on that question: `{"id":"q3","updated":true,"rec":{"option":"a","why":"..."}}`.

```bash
folio interview patch <ticket> <<'JSON'
{"questions":[
  {"id":"q1","status":"answered","answer":{"kind":"accept","option":"b"}},
  {"id":"q4","round":2,"title":"Where do edges leave a node","body":"","deps":["q1"],
   "options":[{"k":"a","text":"Bottom to top"},{"k":"b","text":"Left to right"}],
   "rec":{"option":"a","why":"Reads like the frontier order."}}],
 "terms":[{"term":"frontier","def":"decisions with no open blockers","avoid":["queue"]}],
 "agent":{"handled":1}}
JSON
```

## Patch rules the server enforces

- `null` deletes an optional key: `note`, and a question's `deps`, `body`, `options`, `durable`, `updated`, `answer` or `explore`. Other question fields refuse it.
- Questions merge by `id`, one level deep, each given field replaced whole. Terms merge by `term`. `thread` only appends.
- A new question needs `round`, `title` and `rec`. `rec` is `{option, why}` with options and `{text, why}` without. Options are absent or 2 to 4, lettered a to d.
- A round holds at most 3 questions and an interview at most 200. `deps` name existing questions and cannot cycle.
- Unknown keys are refused, and `agent` takes only `handled`. The server sets the agent to working when `pending` returns Sends, back to waiting on a patch with `handled` or on `finish`, and stamps times you omit.
- `patch` prints one summary line, such as `round 3: 2 questions added, 1 answered, handled 7`.

## Durable questions

Set `"durable": true` on a question only when all three are true:

1. The decision is hard to reverse.
2. A future reader would find it surprising without context.
3. It came from a real trade-off between genuine options.

`finish` turns each answered durable question into a `proposed` ADR (see `folio skills get --reference adrs`). The user who runs `finish` becomes its creator, so only that user can accept it.

## Finishing

`finish` is refused before the first question and while any question is open, so the user defers what they will not answer. It starts from the page's Finish, which arrives as a `finish` action in a Send, or from the user saying finish in the chat.

1. Show the user the proposed one-line answer, the locked decisions and the durable questions in the chat. The user can confirm, or remove a durable flag.
2. Run `finish` once they confirm. In one transaction the server writes the doc as the ticket's resolution entry, writes the ADRs, closes the ticket and locks the page. A finished interview is read-only; reopening the ticket starts a new one.

The doc is self-contained: summary, Terms with their Avoid lists, Why, Locked decisions with the options rejected and why, Routine choices, Verified facts, Risks, Deferred, Open threads. It stays under 500000 characters, so summarise routine choices instead of pasting threads. For each deferred question and open thread, ask whether it becomes a decision ticket on the map, fog in the map's Not yet specified, or stays in the doc only.
