# folio CLI

folio stores a project workspace as Markdown in a directory. The CLI is the
only interface. Every data command accepts `--json` for machine-readable output.

## Find the workspace

Use `--root PATH`, set `FOLIO_ROOT`, or run from inside a workspace. The CLI
walks up to the nearest `folio.toml`.

## Read before you work

```
folio resume PROJECT TICKET
```

This prints the ticket, the latest handoff, open children, plans, docs, and
recent logs. Read the handoff outcome first. It is `succeeded` when the previous
session finished its step and `failed` when it could not.

## Write as you work

```
folio log write "What changed and why" --project PROJECT --ticket TICKET
folio doc create "Provider quirks" --project PROJECT --ticket TICKET --body -
folio handoff write "State, next, traps" --project PROJECT --ticket TICKET --outcome succeeded
```

Use `-` to read a body from stdin. A handoff belongs to one ticket and requires
`--outcome succeeded|failed`. `failed` means the session could not finish, not
that the result was bad.

## Create and update work

```
folio ticket create "Title" --project PROJECT --priority high --size 3 --tags frontend,bug
folio ticket update PROJECT TICKET --note "Where it stands"
folio ticket update PROJECT TICKET --expect-updated-at 2026-12-03T12:00:00Z --note "Safe update"
folio ticket resolve PROJECT TICKET "The answer" --detail -
folio ticket children PROJECT TICKET
```

`--expect-updated-at` rejects the write if the ticket changed since that
timestamp. Read the current value from `folio ticket show --json` first.

## Search and navigate

```
folio search "callback state" --project PROJECT
folio project list
folio ticket list --project PROJECT --status open,in_progress
```

## Sync

The workspace is plain Markdown, so Git is optional transport.

```
folio sync status
folio sync init
folio sync pull
folio sync commit -m "session: oauth state"
folio sync push
```

Mutating commands take an exclusive lock in `.folio/`. If a command fails with
"workspace is locked", wait for the other process to finish.

## Rules

- Read `resume` before changing a ticket.
- Write one fact per line, with `##` headings for sections.
- Never claim a verification result you did not run.
- Never claim a handoff was written when the command failed.
- Use `--json` when you need to parse output.
- Run `folio skills` to print this guide again.
