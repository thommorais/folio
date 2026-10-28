---
name: folio-verify
description: Verify a change with folio-verify. Use it before you say that work is done, when the user asks you to check, test, lint or type-check a change, or when you must know if a change breaks the build. folio-verify runs the checks that the repo declares and reports measured results.
---

# folio-verify

`folio-verify` runs the checks of a repo and reports the results. Use it to verify a change. Do not run the checks yourself.

## Rules

1. Do not run lint, type, test or security commands yourself to verify a change. Run `folio-verify`.
2. Run `folio-verify` before you tell the user that a change is complete.
3. Report the results that `folio-verify` gives. Do not change them.
4. A check with status `not_configured` did not run. Do not say that it passed.
5. If the environment variable `FOLIO_VERIFY_INNER` is `1`, `folio-verify` started you. Do not run `folio-verify`.

## Run it

Run it from the root of the repo. In a monorepo, the root is correct: `folio-verify` also checks each package that holds a changed file, and each package that depends on one of them.

```sh
folio-verify --goal "<one line: what you changed>" --format json
```

Use these flags when necessary:

| Flag | Use |
| --- | --- |
| `--goal "<text>"` | Give one line that tells what you changed. Always use it. |
| `--format json` | Get the report as JSON. Use it when you read the report. |
| `--changed-only` | Check only the changed files, where the tool of the repo accepts file paths. |
| `--test <file>` | Run only the test check, on one test file. Use it for each red and green step of TDD. |
| `--scope types,lint` | Run only these checks. The checks are `types`, `lint`, `test`, `ui` and `security`. |
| `--skip test` | Do not run these checks. |
| `--repo <path>` | Verify a repo that is not the current directory. |
| `--timeout 20m` | Set the time limit for each check. The default is 10 minutes. |
| `--ticket <id>` | Write a summary of the run as a work log on this folio ticket. Use it when you work on a folio ticket. |
| `--plan <id>` | Write the summary on this folio plan. Do not use it with `--ticket`. |
| `--propose` | Get proposed commands for checks with status `not_configured`. |
| `--write-proposals` | Write the proposals to `.verify.yaml`. Use it only when the user tells you to. |

If the command is not found, tell the user that `folio-verify` is not installed. Do not run the checks in its place.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | No check failed. |
| `1` | One or more checks failed. |
| `2` | `folio-verify` could not run. Read the error and tell the user. |

## Read the report

The JSON report has these fields:

- `measured.checks`: one item for each check. These are facts.
  - `name`: the check, for example `lint`.
  - `package`: the workspace package of the check, for example `packages/ui`. A check without `package` is a check of the directory where `folio-verify` ran.
  - `status`: `pass`, `fail`, `not_configured` or `skipped`.
  - `command` and `source`: the command that ran, and the file that declares it.
  - `exit_code`, `duration_ms`: the result of the command.
  - `output`: the output of a failed check.
  - `reason`: why a check is `skipped`.
  - For the `ui` check, `output` gives the status of the page, the uncaught errors, the `console.error` lines and the path of the screenshot.
- `judgment`: text from a model. A judgment is not a fact.
  - `kind` is `failure` for a failed check. Use it to find the problem quickly, then read `output` to confirm.
  - `kind` is `ui` for the UI check. The model read the screenshot and compared it with `--goal`. `evidence` is the path of the screenshot. Open the screenshot to confirm.
  - `kind` is `proposal` for a proposed command. `lines` is a `.verify.yaml` snippet, and `evidence` gives the files and lines that the proposal is based on. A proposed command did not run.
- `changed_files`: the files that the change touches.
- `notes`: problems that occurred during the run.

## After a failure

1. Read `output` of each check with status `fail`.
2. Repair the cause in the code.
3. Run `folio-verify` again with the same flags.
4. Do not tell the user that the work is complete until no check fails.

If you cannot repair a failure, tell the user which check failed and give the important lines of `output`.

## Configuration

`folio-verify` finds the checks in `package.json` scripts, Makefile and justfile targets, and tool configuration files. A `.verify.yaml` file at the root of the repo overrides them. Change `.verify.yaml` only when the user tells you to.

If a check has status `not_configured`, you can run `folio-verify` with `--propose`. Show the proposals to the user. Write them only when the user tells you to: run `folio-verify` with `--write-proposals`, then run `folio-verify` again.
