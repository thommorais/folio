---
name: folio-verify
description: Verify a change with folio-verify. Use it before you say that work is done, and when you must test, lint or type-check a change.
---

# folio-verify

## Rules

1. Do not run lint, type, test or security commands yourself. Run `folio-verify`. The guard rejects recognized direct check commands.
2. Run `folio-verify` before you tell the user that a change is complete.
3. Report the results that `folio-verify` gives. Do not change them.
4. A check in `not_configured` did not run. Do not say that it passed.
5. If `FOLIO_VERIFY_INNER` is `1`, `folio-verify` started you. Do not run `folio-verify`.
6. If the command is not found, tell the user that `folio-verify` is not installed. Do not run the checks in its place.

## Run it

The command guard recognizes common check tools, package scripts, Node test mode, Nx check targets, and cargo check commands.
Nx targets include `test`, `test:*`, `lint`, `lint:*`, `typecheck`, `type-check`, `types`, `check-types`, `tsc`, `vet`, and `check`.
It handles direct targets, `run`, `run-many`, and `affected` through supported package managers.
Cargo subcommands include `test`, `t`, `check`, `c`, `clippy`, `nextest`, `audit`, and `deny`.
Custom target aliases and arbitrary shell programs can escape recognition. The guard is not a sandbox.

Run it from the root of the repo. It also checks each workspace package that holds a changed file, and each package that depends on one.

Checks run without model calls by default. A goal describes the run and does not enable model interpretation.
Use model interpretation only when deterministic diagnostics are insufficient or the user requests it.

```sh
folio-verify --goal "<one line: what you changed>" --format json
```

For each red and green step of TDD, run one test file:

```sh
folio-verify --test <file> --format json
```

| Flag | Use |
| --- | --- |
| `--ticket <id>` | Write the run log on this folio ticket. Use it when you work on a ticket. It also keeps the complete output of each failed check. |
| `--plan <id>` | Write the run log on this folio plan, and keep outputs as `--ticket` does. |
| `--scope types,lint` | Run only these checks: `types`, `lint`, `test`, `ui`, `security`. |
| `--skip test` | Do not run these checks. |
| `--changed-only` | Give only the changed files to the tools that take file paths. |
| `--base <ref>` | Select packages from the commits since the merge base of `<ref>` and `HEAD`, plus uncommitted files. |
| `--all` | Select every workspace package. |
| `--timeout 20m` | Set the time limit for each check. The default is 10 minutes. |
| `--full` | Give every field of every check. Use it only when the compact report is not sufficient. |
| `--interpret` | Ask the model to explain failed checks. |
| `--judge-ui` | Ask the model to judge the UI screenshot against `--goal`. |
| `--no-model` | Reject options that request model calls. |
| `--propose` | Get proposed commands for the checks in `not_configured`. |
| `--write-proposals` | Write the proposals to `.verify.yaml`. Use it only when the user tells you to. |

Do not use `--test` with `--scope`, `--skip` or `--changed-only`.
Do not combine `--no-model` with `--interpret`, `--judge-ui`, `--propose`, or `--write-proposals`.

Without `--base` or `--all`, a run covers only uncommitted changes. After you commit, use `--base`.

Do not use `--all` with `--base` or `--changed-only`. Do not use `--test` with `--base` or `--all`.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | No check failed. |
| `1` | One or more checks failed, or the run was stopped. |
| `2` | `folio-verify` could not run. Read the error and tell the user. |

## Read the report

- `outcome`: the result of the run. Only `passed` verifies the change.
  - `passed`: each check that must run did run, and no check failed.
  - `failed`: a check failed.
  - `incomplete`: no check failed, but a check that must run did not run. Tell the user which one.
  - `cancelled`: the run was stopped.
  - `error`: the program of a check could not start. Read `failures`.
- `missing_required`: the checks that `required` in `.verify.yaml` lists and that did not run. `--scope`, `--skip` and `--test` can cause this. Before you say that work is done, run without them.
- `failed`: `true` when a check failed or could not start.
- `passed` and `not_configured`: check names. In a workspace, a name is `package:check`.
- `skipped`: each skipped check, with `reason`.
- `complete`: `false` when a check that must run did not run on part of the selection. `failed: false` with `complete: false` does not verify the full change. Tell the user what did not run.
- `selection`: how the packages were selected.
  - `mode`: `worktree`, `base` or `all`. `base_commit` and `head_commit` give the revisions.
  - `packages`: each selected package, with `reason`. `excluded`: the packages that were not selected.
- `failures`: each failed check, with `command`, `source`, `exit_code` and `output`.
  - `output` holds the last lines. When `output_cut` is `true`, read `diagnostics` first: it comes from the complete output.
  - `diagnostics`: each failure with `name` (test or rule), `file`, `line`, `message` and `count`. The `id` stays the same when only the line moves. `parser: fallback` means that the format is not known, so these lines are a guess.
    When a command prints JSON, `folio-verify` reads the failures from it, and `output` leaves that JSON out. A Go test has its package in `name`.
  - `diagnostics_note`: what was shortened, left out or not recognized. Tell the user when it says that diagnostics are left out.
- `judgment`: text from a model. A judgment is not a fact.
  - `kind: failure` tells where the problem is. Read `output` to confirm.
  - `kind: ui` compares the screenshot with `--goal`. Open the screenshot at `evidence` to confirm.
  - `kind: proposal` gives a `.verify.yaml` snippet in `lines`. A proposed command did not run.
- `commentary`: what `fallow` found in the changed files. It does not fail the run.
  - `verdict`: `pass`, `warn` or `fail`. A CI job that runs `fallow` can fail on `fail`.
  - `findings`: the new and worsened findings. `omitted` counts the findings that are not in the list.
- `notes`: problems that occurred during the run, and what was kept with the run log. The kept outputs are for the user. Do not open them: read `diagnostics` and `output`.

## Read a saved run again

Each run is saved on this computer, up to the last 200 for each repository, and the last 50 `--test` runs that passed. These commands do not run a check:

- `folio-verify show <run_id>`: the report again, with every diagnostic. Without an id it shows the latest run of this folder.
- `folio-verify show <run_id> --diagnostic <id>`: one failure with a longer message.
- `folio-verify runs`: the saved runs of this folder.
- `folio-verify send <run_id>`: write the run log on the ticket or plan of the run. Use it when `notes` says that the run log was not written. It does not write the same run twice. `--ticket` or `--plan` gives another place.

`current` says if the run still describes the repository:

- `true`: the files and the tool versions are the same. A commit of the same files does not change this.
- `false`: something changed after the run. `changed_files` and `changed_tools` name it. Do not use the run as proof. Run `folio-verify` again.
- `null`: it is not known. `current_reason` says why.

## After a failure

1. Read `diagnostics` and `output` of each item in `failures`. When a message is cut, use `folio-verify show <run_id> --diagnostic <id>`.
2. Repair the cause in the code.
3. Run `folio-verify` again with the same flags.
4. If you cannot repair it, tell the user which check failed and give the important lines of `output`.

## Configuration

Change `.verify.yaml` only when the user tells you to. For checks in `not_configured`, run `folio-verify --propose` and show the proposals to the user. Write them only when the user tells you to.
