# folio ADRs

An ADR keeps one hard-to-reverse decision and its reason. `interview finish`
creates a `proposed` ADR for each answered durable question and prints
`proposed ADR-0007: <title>`. Every command takes `ADR-0007`, `adr-7` or `7`.

```bash
folio adr list [--status proposed]   # REF STATUS TITLE, by number
folio adr show <adr>                 # MADR markdown; --json for the record
folio adr history <adr>              # every version, oldest first
folio adr revise <adr> --why "..." --good "..." --bad "..."
folio adr accept|reject|deprecate <adr>
folio adr supersede <adr>            # a proposed copy you then revise and accept
folio adr export [--dir <path>]      # NNNN-slug.md files and a README.md index
```

- Revise only a `proposed` ADR. Each flag replaces its field; a list flag
  (`--driver`, `--good`, `--bad`, `--link`) replaces the whole list.
- After a finish, add what the interview could not know: `--why` when the user
  picked another option than the recommendation, and the consequences.
- Only the ADR's creator accepts, rejects or deprecates it. The user approves
  outside folio, so accept an ADR only when the user tells you to.
- An accepted ADR is fixed. To change it: `supersede`, revise the copy, accept
  the copy. That marks the old ADR as superseded.
- Export is optional; folio stays the source of truth. It writes to `docs/adr`
  at the git root and rewrites only its own files. It writes nothing when
  another file holds an ADR number or `README.md` is not folio's.
