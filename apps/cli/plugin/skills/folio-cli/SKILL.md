---
name: folio-cli
description: How to drive the folio CLI, the `folio` command for projects, tickets, plans, work logs, journal, docs and architecture decision records (ADRs). Use when reading or writing anything in a folio workspace, when a task mentions folio tickets/plans/worklogs/journal/docs/ADRs, when proposing, revising, accepting, superseding or exporting an ADR, when resuming or ending a session on a ticket, when running wayfinder against folio, or when `folio` appears in a command.
---

# folio CLI

The guide ships with the installed `folio` binary, so it always matches the commands you can run.

1. Before the first `folio` command in a session, run `folio skills get` and follow it.
2. For one topic, run `folio skills get --reference <name>`. `folio skills get --help` lists the names.
3. If `folio skills get` fails with an unknown command, the binary is older than this plugin. Tell the user to update folio.
