use folio_domain::EntryKind;

use crate::cli::{CaptureCommand, Cli, Command, HandoffCommand};
use crate::context;

mod checkout;
mod claim;
mod crystal;
mod decision;
mod distill;
mod entry;
mod feedback;
mod flags;
mod handoff;
mod hook;
mod init;
mod input;
mod interview;
mod knowledge;
mod link;
mod log;
mod maintenance;
mod pin;
mod plan;
mod project;
mod provenance;
mod review;
mod rule;
mod search;
mod session;
mod setup;
mod skills;
mod status;
mod sync;
mod ticket;
mod transfer;

pub(crate) use checkout::checkout_of;
pub(crate) use session::{resolve_session_ticket, ticket_handed_off_by};

pub fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::Init {
            name,
            path,
            agent,
            hooks,
            project,
            git,
            force,
            connect,
        } => init::run(init::Init {
            root: cli.root,
            name,
            path,
            agent,
            hooks,
            project,
            git,
            force,
            connect,
        }),
        Command::Use {
            project,
            clear,
            here,
        } => init::select_project(cli.root, project, clear, here),
        Command::Status => status::status(cli.root),
        Command::Stats { since } => status::stats(cli.root, since),
        Command::Backfill { dry_run } => maintenance::backfill(cli.root, dry_run),
        Command::Purge {
            project,
            older_than,
            yes,
        } => maintenance::purge(cli.root, project, older_than, yes),
        Command::Doctor => status::doctor(cli.root),
        Command::Project { command } => project::run(cli.root, command),
        Command::Ticket { scope, command } => ticket::run(cli.root, scope.project, command),
        Command::Plan { scope, command } => plan::run(cli.root, scope.project, command),
        Command::Doc { scope, command } => {
            entry::run(cli.root, scope.project, EntryKind::Doc, command)
        }
        Command::Journal { scope, command } => {
            entry::run(cli.root, scope.project, EntryKind::Journal, command)
        }
        Command::Log { scope, command } => log::logs(cli.root, scope.project, command),
        Command::Worklog { scope, command } => log::worklog(cli.root, scope.project, command),
        Command::Review { scope, command } => review::run(cli.root, scope.project, command),
        Command::Handoff { scope, command } => handoff::handoffs(cli.root, scope.project, command),
        Command::Handoffs {
            scope,
            ticket,
            all,
            page,
        } => handoff::handoffs(
            cli.root,
            scope.project,
            HandoffCommand::List {
                ticket,
                all,
                archived: false,
                page,
            },
        ),
        Command::Stop {
            scope,
            ticket,
            note,
            drafting,
            outcome,
            allow_dirty,
        } => handoff::stop(
            cli.root,
            scope.project,
            ticket,
            note,
            drafting,
            outcome,
            allow_dirty,
        ),
        Command::Resume {
            scope,
            ticket,
            compact,
        } => handoff::resume(cli.root, scope.project, ticket, compact),
        Command::Search {
            query,
            scope,
            all,
            as_of,
            kind,
            tags,
            page,
        } => search::run(cli.root, query, scope.project, all, as_of, kind, tags, page),
        Command::Tags { scope } => search::tags(cli.root, scope.project),
        Command::Knowledge { command } => knowledge::run(cli.root, command),
        Command::Sync { command } => sync::run(cli.root, command),
        Command::Flags {
            scope,
            stale_days,
            orphan_days,
        } => flags::list(cli.root, scope.project, stale_days, orphan_days),
        Command::Context {
            scope,
            ticket,
            rules,
        } => context::show(cli.root, scope.project, ticket, rules),
        Command::Distill {
            session,
            scope,
            candidates,
            apply,
        } => distill::run(cli.root, scope.project, &session, &candidates, apply),
        Command::Crystal { scope, command } => crystal::run(cli.root, scope.project, command),
        Command::Export { scope, dir } => transfer::export(cli.root, scope.project, &dir),
        Command::Import { dir } => transfer::import(cli.root, &dir),
        Command::Link { scope, command } => link::run(cli.root, scope.project, command),
        Command::Pin {
            scope,
            reference,
            kind,
        } => pin::pin(cli.root, scope.project, reference, kind),
        Command::Unpin {
            scope,
            reference,
            kind,
        } => pin::unpin(cli.root, scope.project, &reference, kind),
        Command::Rule { scope, command } => rule::run(cli.root, scope.project, command),
        Command::Connect { skill } => skills::connect(skill),
        Command::Integrations { command } => skills::integrations(command),
        Command::Skills { command } => skills::run(command),
        Command::Decision { scope, command } => decision::run(cli.root, scope.project, command),
        Command::Interview { scope, command } => interview::run(cli.root, scope.project, command),
        Command::Feedback { scope, command } => feedback::run(cli.root, scope.project, command),
        Command::Claim {
            ticket,
            scope,
            ttl_minutes,
            session,
            force,
        } => claim::claim(cli.root, scope.project, ticket, ttl_minutes, session, force),
        Command::Release { ticket, scope } => claim::release(cli.root, scope.project, ticket),
        Command::Claims { scope } => claim::claims(cli.root, scope.project),
        Command::Note {
            body,
            scope,
            ticket,
            plan,
            kind,
            title,
            tags,
            outcome,
            resolve,
        } => log::note(
            cli.root,
            body,
            scope.project,
            ticket,
            plan,
            kind,
            title,
            tags,
            outcome,
            resolve,
        ),
        Command::Capture {
            command:
                CaptureCommand::Hook {
                    observed: Some(event),
                    ..
                },
        } => crate::capture::observe(cli.root, &event),
        Command::Capture {
            command: CaptureCommand::Hook { event, .. },
        } => hook::run(cli.root, event.as_deref().unwrap_or_default()),
        Command::Capture {
            command: CaptureCommand::Action(action),
        } => crate::capture::run(cli.root, action),
        Command::Hook { event } => hook::run(cli.root, &event),
        Command::Session { scope, command } => session::run(cli.root, scope.project, command),
    }
}
