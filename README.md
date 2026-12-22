# folio

The shared channel between developers and their coding agents: tickets, plans,
work logs and docs, scoped per project, reachable from any client.

folio is local-first. A workspace is a directory of Markdown files with YAML
frontmatter, committed to the project's own Git repository. The `folio` CLI is
the interface; the Tauri desktop shell reads and writes the same files. There is
no server, no account and no database to sync. Git is how a workspace moves
between machines and how teammates share it.

## Layout

| Path | What it is |
| --- | --- |
| `apps/cli` | Rust CLI (`folio`): composition root, terminal interface and agent guide. |
| `apps/desktop` | Tauri 2 desktop shell: SolidJS UI over the Rust application layer. |
| `apps/verify` | Rust CLI (`folio-verify`): runs the lint, type, test, UI and security checks of a repository. |
| `apps/review` | Rust CLI (`folio-review`): two agents review a change and the human decides. |
| `packages/verify-events` | Events that `folio-verify` and `folio-review` send to the desktop app over a local socket. |
| `packages/desktop-core` | Domain types and ports of the desktop UI. |
| `packages/desktop-adapter-tauri`, `packages/desktop-adapter-fixtures` | Tauri and demo-data implementations of those ports. |
| `packages/folio-domain` | Entities, value objects, validation and domain errors. |
| `packages/folio-application` | Ports and use cases. |
| `packages/folio-adapter-markdown` | Markdown, filesystem and workspace lock implementation of the ports. |
| `packages/folio-adapter-git` | Git status, pull, commit and push implementation of the sync port. |
| `packages/folio-adapter-claude` | Claude Code transcript discovery, parsing and tailing. |
| `packages/folio-adapter-pocketbase` | Read-only importer for an old PocketBase SQLite database. |
| `packages/folio-search` | In-process search index shared by the CLI and the desktop. |
| `apps/pipelined-chrome-extension` | Separate browser extension product, built on `@thom/pipelined-ui`. |
| `packages/workspace-tools`, `packages/typescript-config` | Nx generators and shared tooling for the monorepo. |

The Rust crates form one Cargo workspace at the repository root, and the
JavaScript and TypeScript projects are pnpm workspace packages under `apps/` and
`packages/`. Nx runs both: each crate exposes `build`, `test`, `typecheck`,
`lint`, `format` and `clean` scripts that shell out to `cargo`.

Dependencies point inward: `folio-domain` depends on nothing local,
`folio-application` depends only on the domain, and the adapters depend on the
domain and application. Only the Markdown adapter reads or writes files.

## Getting started

```bash
pnpm install
pnpm cli:install      # cargo build --release, then install `folio` on PATH
cd path/to/repo
folio init --agent claude   # or codex, or both
folio status
```

`folio init` writes `folio.toml`, the workspace directories and an agent block
(`CLAUDE.md`, `AGENTS.md`). `folio skills` prints the agent guide that ships in
`apps/cli/AGENT.md`.

Daily use:

```bash
folio use acme-web --here
folio ticket create "OAuth callback" --priority high
folio resume oauth-callback
folio log write "wired the callback" --ticket oauth-callback
folio handoff write - --ticket oauth-callback --outcome succeeded
folio sync commit -m "ticket: oauth callback" && folio sync push
```

Every command accepts `--json` for agents and scripts. `folio doctor` checks the
workspace, while `folio stats` reports capture and sync counts.

## Desktop

```bash
pnpm desktop:dev     # Vite dev server plus the Tauri shell
pnpm desktop:bundle  # release bundle
```

Open a folder that contains `folio.toml`. The shell covers Home, Inbox, My work,
Knowledge, Checks, the project Overview, Tickets, Plans, Docs, Activity, Journal
and Decisions, plus Interviews, Recent, Search, Settings and a command palette
on `cmd+k`. Checks shows `folio-verify` runs from any repository while they run,
and the `folio-review` reviews that wait for your decision.

The desktop app creates and edits tickets, plans, docs and knowledge notes,
creates journal entries, answers and finishes interviews, revises decisions and changes their
status. Finishing an interview resolves its ticket and proposes decisions. These
tasks need the CLI: propose or supersede a decision, delete a record, and set
the assignee or due date of a ticket.

## Development

```bash
pnpm build           # nx run-many -t build (Rust crates, extension, desktop)
pnpm test            # nx run-many -t test
pnpm typecheck       # cargo check and tsc across projects
pnpm lint            # oxlint for JS/TS
pnpm lint:rust       # cargo clippy --workspace --all-targets -D warnings
pnpm format          # oxfmt plus cargo fmt
```

Rust-only shortcuts: `pnpm cargo:build`, `pnpm cargo:test`, and
`cargo test -p folio-domain` from the root. `pnpm local:install` installs the
CLI and bundles the desktop app in one step.

## Docs

- [Backend architecture, workspace layout and every command](BACKEND.md)
- [Agent value and proposed solutions](docs/product/agent-value-and-solutions.md)
- [Automatic capture](docs/product/automatic-capture.md)
- [UI redesign brief](docs/ui/redesign-brief.md)
- [Desktop implementation status](docs/ui/desktop-status.md)
