# folio

The shared channel between developers and their coding agents: tickets, plans,
decisions, work logs and docs, grouped by project.

folio is local-first. A workspace is a folder of Markdown files with YAML
frontmatter in a Git repository. There is no server and no account. Git moves a
workspace between machines and shares it with teammates.

| Tool           | What it does                                                                  |
| -------------- | ----------------------------------------------------------------------------- |
| `folio`        | CLI for people and agents. Reads and writes the workspace.                    |
| folio desktop  | Tauri app over the same files, with live checks and reviews.                  |
| `folio-verify` | Runs the type, lint, test, UI and security checks that a repository declares. |
| `folio-review` | Two agents review a change, and a human decides.                              |

## Install

### From a release

Each [release](https://github.com/thommorais/folio/releases) has the desktop app and
the three commands for a Mac with Apple silicon.

1. Download `folio-commands_<version>_aarch64.tar.gz` and put the commands on your
   `PATH`:

   ```bash
   mkdir -p ~/.local/bin
   tar -xzf folio-commands_<version>_aarch64.tar.gz -C ~/.local/bin
   ```

2. Install the Claude Code plugins. They load in every new session:

   ```bash
   folio-verify plugin install
   folio-review plugin install
   ```

3. Open `folio_<version>_aarch64.dmg` and move folio to Applications.

The app is not notarized, so macOS blocks it on the first start. Open System
Settings, go to Privacy & Security, and select Open Anyway. macOS can also block
commands that a browser downloaded. To allow them, run
`xattr -d com.apple.quarantine ~/.local/bin/folio*`.

To check where a file was built, run
`gh attestation verify <file> --repo thommorais/folio`.

### From the source

You need Node 26 (see `.nvmrc`), pnpm 12, stable Rust and Git. The desktop app also
needs the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/).
The plugins need Claude Code.

1. Get the code and its dependencies:

   ```bash
   git clone https://github.com/thommorais/folio.git
   cd folio
   pnpm install
   ```

2. Install the three commands:

   ```bash
   pnpm cli:install                                # folio
   pnpm --filter @thom/verify install:verify       # folio-verify
   pnpm --filter @thom/review install:review       # folio-review
   ```

   They go to `~/.local/bin`, which must be on your `PATH`. Set `PREFIX` to use
   another folder.

3. Install the Claude Code plugins. They load in every new session:

   ```bash
   folio-verify plugin install
   folio-review plugin install
   ```

4. Build the desktop app:

   ```bash
   pnpm desktop:bundle
   ```

   On macOS, open the `.dmg` file in `target/release/bundle/dmg` and move folio to
   Applications.

5. Check the version:

   ```bash
   folio --version                                 # folio 1.0.0
   ```

To update, run `git pull` and do steps 1 to 4 again, without the clone. Keep the
commands, the plugins and the app on the same version.

## Set up

One workspace can hold all your projects. Keep it in its own folder, outside your
code repositories.

1. Create the workspace:

   ```bash
   folio init --path ~/folio-data --name "My work"
   ```

2. Add this line to your shell profile, then open a new terminal:

   ```bash
   export FOLIO_ROOT="$HOME/folio-data"
   ```

3. Connect each code repository:

   ```bash
   cd path/to/repo
   folio init --project "Acme Web" --agent claude --hooks
   ```

   This creates the project and makes it the default for the folder. It also adds a
   block for the agent to `CLAUDE.md`. `--hooks` captures Claude Code sessions. The
   hooks go in `.claude/settings.local.json`, which holds local paths: do not commit
   it. For Codex, use `--agent codex` without `--hooks`. It writes `AGENTS.md`.

4. Check the setup from the same folder:

   ```bash
   folio doctor
   ```

   It shows the workspace, the project of the folder, the agent blocks and the hooks.

5. Put the workspace in Git:

   ```bash
   folio sync init
   folio sync commit -m "workspace: start"
   git -C ~/folio-data remote add origin <url>     # a private repository
   git -C ~/folio-data push -u origin HEAD
   ```

   The first push sets the upstream branch. After it, `folio sync push` works.

6. Open the desktop app and select `~/folio-data`.

## Quick start

Work on a ticket:

```bash
folio ticket create "OAuth callback" --priority high
folio claim oauth-callback
folio resume                       # the project: goal, blockers and next tickets
folio resume oauth-callback        # the ticket and its last handoff
folio log write "Connected the callback" --ticket oauth-callback
folio handoff write "Next: refresh tokens" --ticket oauth-callback --outcome succeeded
```

Save and share it:

```bash
folio sync commit -m "ticket: oauth callback"
folio sync push                    # needs a Git remote
```

- `folio skills` prints the agent guide.
- `--json` works on every data command.
- `--root` or `FOLIO_ROOT` selects a workspace in another folder.
- `folio doctor` checks the workspace.

[BACKEND.md](BACKEND.md) describes the file format and the commands.

## Checks and reviews

Run the checks from the root of any repository:

```bash
folio-verify --goal "Add the OAuth callback"
```

`folio-verify` finds the checks in `package.json` scripts, Makefile and justfile
targets, and tool configs. A `.verify.yaml` file overrides them. A check that the
repository does not declare is reported as `not_configured`. In a repository that declares
`fallow`, the report also has its findings on the changed files as `commentary`.
They do not fail the run.

`required` in `.verify.yaml` lists the checks that must run:

```yaml
required: [types, lint, test]
```

A run without one of them has the outcome `incomplete`, and a check outside the list can be
left out. A package without its own list uses the list of the root. Without any list, every
requested check must run. The other outcomes are `passed`, `failed`, `cancelled` and `error`.

Each run is saved on this computer, up to the last 200 for each repository. One-file
test runs that pass have their own limit of 50. `folio-verify runs` lists the
runs of a folder. `folio-verify show <run id>` gives one again, and `--diagnostic <id>`
gives one failure of it. Neither runs a check. `current` says if the files and tool
versions are still the same as in that run.

When folio was not available, `folio-verify send <run id>` writes the run log later. It keeps
the time of the run, and it does not write the same run twice.

With `--ticket` or `--plan`, it writes the run to a folio work log and keeps the complete
output of each failed check beside it, as
`projects/<project>/entries/logs/<log id>.<check>.log.gz`. Read one with `gzcat`.

- `folio sync` commits these files and pushes them with the rest of the workspace. Known
  secret formats are replaced first, but other secrets can remain. Use a private repository.
- An output over 2 MB keeps its first and last 1 MB. While a check runs, `folio-verify`
  holds the first and last 16 MB of its output.
- `folio purge` removes the files of a deleted work log. They have no other expiry.
- Compression keeps the outputs out of text searches. It does not stop an agent that has
  your file permissions and opens the file on purpose.

`folio-review start --base <commit>` runs `folio-verify` and opens a review. The
first agent records its findings, and the second agent reviews without seeing
them. Only a person can run `folio-review decide`.

## Desktop

```bash
pnpm desktop:dev      # development app
pnpm desktop:bundle   # release build
```

Open a folder that contains `folio.toml`, or create a workspace in the app.
Press `cmd+k` to search and `?` to see the shortcuts.

The app creates and edits tickets, plans, docs and knowledge notes. It also
creates journal entries and logs, answers interviews, revises decisions and
syncs with Git. Checks shows `folio-verify` runs from any repository while they
run, and the reviews that wait for your decision. Install the app and the
commands from the same version.

Some tasks need the CLI: propose or supersede a decision, and delete a record.

The [desktop status page](docs/ui/desktop-status.md) lists the screens and the
known limits.

## Repository layout

| Path                                                                                                   | What it is                                                   |
| ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------ |
| `apps/cli`                                                                                             | The `folio` command and the agent guide, `AGENT.md`.         |
| `apps/verify`, `apps/review`                                                                           | The `folio-verify` and `folio-review` commands.              |
| `apps/desktop`                                                                                         | Desktop app: SolidJS UI, and the Tauri shell in `src-tauri`. |
| `packages/folio-domain`                                                                                | Entities, validation and domain errors.                      |
| `packages/folio-application`                                                                           | Use cases and the ports that adapters implement.             |
| `packages/folio-adapter-markdown`                                                                      | Workspace files and the workspace lock.                      |
| `packages/folio-adapter-git`                                                                           | Git status, pull, commit and push.                           |
| `packages/folio-adapter-claude`                                                                        | Reads Claude Code transcripts.                               |
| `packages/folio-bootstrap`                                                                             | Builds the use cases for the CLI and the desktop app.        |
| `packages/folio-search`                                                                                | Search index shared by the CLI and the desktop app.          |
| `packages/verify-events`                                                                               | Events that the checks and reviews send to the desktop app.  |
| `packages/claude-runner`                                                                               | Starts `claude` for the checks and reviews, with a timeout.  |
| `packages/plugin-setup`                                                                                | Installs the Claude Code plugins.                            |
| `packages/desktop-core`                                                                                | Domain types and ports of the desktop UI.                    |
| `packages/desktop-adapter-tauri`, `packages/desktop-adapter-fixtures`                                  | Tauri and demo-data implementations of those ports.          |
| `packages/safe-return`, `packages/try-catch`, `packages/utils`, `packages/libs`, `packages/idle-queue` | Small TypeScript helpers.                                    |
| `packages/workspace-tools`, `packages/typescript-config`                                               | Nx generators and shared TypeScript config.                  |

The Rust crates form one Cargo workspace. The TypeScript projects are pnpm
packages. Nx runs both, because each crate has a `package.json` whose scripts
call `cargo`.

Dependencies point inward: `folio-domain` depends on no local crate,
`folio-application` depends only on the domain, and the `folio-adapter-*` crates
depend only on those two.

## Development

```bash
folio-verify         # the checks of this repository
pnpm build           # every project
pnpm test            # every project
pnpm typecheck       # cargo check and tsc
pnpm lint            # oxlint
pnpm lint:rust       # clippy, warnings fail
pnpm format          # oxfmt and cargo fmt
pnpm fallow          # dead code, duplication and complexity in the TypeScript code
pnpm fallow:audit    # the same, only for what your branch adds to develop
```

`pnpm local:install` installs `folio` and builds the desktop app.

Open pull requests against `develop`. CI runs the fallow audit when a pull
request is ready for review and changes files that fallow covers.

## Release

Run the [Release workflow](https://github.com/thommorais/folio/actions/workflows/release.yml)
from `develop`, or use the GitHub CLI:

```bash
gh workflow run release.yml -f version=minor
```

`version` is `patch`, `minor`, `major` or an exact version. The workflow:

1. Builds the three commands and the desktop app with the new version.
2. Commits the version to `develop` and pushes the tag `v<version>`.
3. Publishes a GitHub release with the files, their checksums and a build attestation.

A failed build leaves no commit and no tag. The publish step fails if `develop` moved
during the build. Run the workflow again in that case.

With `-f dry-run=true`, the workflow only builds, and the files stay on the run for 7
days. A dry run also works from another branch.

`pnpm version:set <version>` sets the same version in every file without a release.

## Docs

- [Backend architecture, workspace layout and commands](BACKEND.md)
- [Desktop app architecture](apps/desktop/README.md)
- [Desktop implementation status](docs/ui/desktop-status.md)
- [Agent value and proposed solutions](docs/product/agent-value-and-solutions.md)
- [Automatic capture](docs/product/automatic-capture.md)
- [UI redesign brief](docs/ui/redesign-brief.md)
