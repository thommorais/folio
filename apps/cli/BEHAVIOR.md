# How to use folio

## Read before you act

- At the start of a session, run `folio resume TICKET`, or `folio context` when no ticket is named.
- Before you debug an error or make a design choice, run `folio search` with the exact error or term.

## Choose the record

| You have | Write |
| --- | --- |
| A step, a finding or a trap on this ticket | `folio note` with `--ticket` |
| State and next step at the end of a session | `folio handoff write` |
| A procedure or a description that stays true | `folio doc create` |
| A fix that helps in other projects | `folio knowledge create` |
| A choice between options that a person made or accepted | `folio decision propose` |
| Records to keep from a long session | `folio distill`, then `--apply` when the user agrees |
| A new record that changes an older one | `folio link add` |

Save decisions, procedures, traps and evidence. Do not save what the code or the
Git history already says.

## Be exact

- Your recommendation is not a human decision. Say who decided.
- Do not say a session was captured when you only wrote a summary.
- Do not report a verify result that you did not see.
- If folio does not answer, say so and continue the work. Do not invent a record.
