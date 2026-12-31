use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "folio", version, about = "Local Markdown workspace")]
pub struct Cli {
    #[arg(long, global = true, env = "FOLIO_ROOT")]
    pub root: Option<PathBuf>,
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Args)]
pub struct Scope {
    #[arg(
        short,
        long,
        global = true,
        help = "project slug; defaults to FOLIO_PROJECT, then to the folder binding of `folio use`"
    )]
    pub project: Option<String>,
}

#[derive(Args, Clone, Copy, Debug, Default)]
pub struct ArchiveFlags {
    #[arg(long, help = "include archived records")]
    pub all: bool,
    #[arg(long, conflicts_with = "all", help = "only archived records")]
    pub archived: bool,
}

impl ArchiveFlags {
    pub fn filter(self) -> folio_domain::audit::Archived {
        folio_domain::audit::Archived::from_flags(self.all, self.archived)
    }
}

#[derive(Args)]
pub struct Page {
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..), help = "maximum rows")]
    pub limit: Option<u32>,
    #[arg(long, default_value_t = 0, help = "rows to skip")]
    pub offset: u32,
}

#[derive(Subcommand)]
pub enum Command {
    Init {
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        path: Option<PathBuf>,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        hooks: bool,
        #[arg(
            long,
            conflicts_with_all = ["agent", "hooks"],
            help = "find the AI tools on this machine and set each one up"
        )]
        connect: bool,
        #[arg(
            long,
            help = "find or create this project and bind the current folder to it"
        )]
        project: Option<String>,
        #[arg(
            long,
            requires = "project",
            help = "record each commit on the agent session that made it"
        )]
        git: bool,
        #[arg(
            long,
            requires = "git",
            help = "replace a post-commit hook folio did not write"
        )]
        force: bool,
    },
    #[command(
        about = "Show or select the default project",
        long_about = "Show or select the default project.\n\nWithout --here it prints a shell command, so each terminal can hold its own project:\n\n  eval \"$(folio use PROJECT)\"\n  eval \"$(folio use --clear)\"\n\n--here binds the current folder and everything below it. FOLIO_PROJECT wins over a binding."
    )]
    Use {
        #[arg(conflicts_with = "clear")]
        project: Option<String>,
        #[arg(long, help = "remove the selection")]
        clear: bool,
        #[arg(
            long,
            help = "bind the current folder instead of printing a shell command"
        )]
        here: bool,
    },
    Status,
    Stats {
        #[arg(
            long,
            value_name = "DAYS",
            value_parser = days,
            help = "limit the loop metrics to this window, such as 30d"
        )]
        since: Option<u32>,
    },
    #[command(
        about = "Fill ticket start, close and archive times from ticket history",
        long_about = "Fill ticket start, close and archive times from ticket history.\n\nReads events.ndjson of each ticket. A time stays empty when no event records it. Values that are set are kept."
    )]
    Backfill {
        #[arg(long, help = "count the tickets to fill and write nothing")]
        dry_run: bool,
    },
    #[command(
        about = "Remove deleted records for good",
        long_about = "Remove deleted records for good.\n\nDeleting a record only marks it, so `restore` can bring it back. Purge removes every deleted record, unlinks what points to it, and removes the logs and handoffs that belong to a purged ticket or plan."
    )]
    Purge {
        #[arg(short, long, help = "purge only this project; leaves knowledge alone")]
        project: Option<String>,
        #[arg(
            long,
            help = "purge only records deleted at least this long ago: 12h, 30d, 2w"
        )]
        older_than: Option<String>,
        #[arg(long, help = "confirm that the records go for good")]
        yes: bool,
    },
    Doctor,
    #[command(about = "List stale, unverified, orphan and drifted records")]
    Flags {
        #[command(flatten)]
        scope: Scope,
        #[arg(long, default_value_t = 90)]
        stale_days: i64,
        #[arg(long, default_value_t = 7)]
        orphan_days: i64,
    },
    #[command(about = "Print what the session-start hook gives an agent")]
    Context {
        #[command(flatten)]
        scope: Scope,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long = "rule", help = "a rule for this run only; repeat for more")]
        rules: Vec<String>,
    },
    #[command(
        about = "Preview records proposed from a session; --apply writes them",
        long_about = "Preview records proposed from a session; --apply writes them.\nThe candidates are a JSON array you write: type (decision, doc or knowledge), title, body, attribution (human-decision, agent-suggestion or mixed), and, for doc and knowledge only, unit_type and importance."
    )]
    Distill {
        session: String,
        #[command(flatten)]
        scope: Scope,
        #[arg(long, help = "JSON file, or - for stdin")]
        candidates: String,
        #[arg(long)]
        apply: bool,
    },
    #[command(about = "Reference pages drawn from three or more records")]
    Crystal {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: CrystalCommand,
    },
    #[command(
        about = "Copy a project, sessions and transcripts included, as files",
        long_about = "Copy a project, sessions and transcripts included, as files.\nKnowledge notes belong to the workspace and are not copied. Read the sessions before you share the folder."
    )]
    Export {
        #[command(flatten)]
        scope: Scope,
        #[arg(long, help = "a new or empty folder")]
        dir: PathBuf,
    },
    #[command(about = "Add an exported project to this workspace")]
    Import {
        dir: PathBuf,
    },
    #[command(about = "Link docs, journal entries and decisions")]
    Link {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: LinkCommand,
    },
    #[command(about = "Pin a ticket, doc or knowledge note, or list the pins")]
    Pin {
        #[command(flatten)]
        scope: Scope,
        reference: Option<String>,
        #[arg(long, value_parser = ["ticket", "doc", "knowledge"])]
        kind: Option<String>,
    },
    #[command(about = "Imported rules wait here until a person accepts them")]
    Rule {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: RuleCommand,
    },
    #[command(about = "Remove a pin")]
    Unpin {
        #[command(flatten)]
        scope: Scope,
        reference: String,
        #[arg(long, value_parser = ["ticket", "doc", "knowledge"])]
        kind: Option<String>,
    },
    #[command(about = "Print the prompt that connects an AI tool to folio")]
    Connect {
        #[arg(long, help = "print the instructions the prompt leads to")]
        skill: bool,
    },
    #[command(about = "State what folio does in each AI tool")]
    Integrations {
        #[command(subcommand)]
        command: IntegrationsCommand,
    },
    #[command(alias = "projects")]
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
    #[command(alias = "tickets")]
    Ticket {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: TicketCommand,
    },
    Plan {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: PlanCommand,
    },
    #[command(alias = "docs")]
    Doc {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: EntryCommand,
    },
    Journal {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: EntryCommand,
    },
    Log {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: LogCommand,
    },
    #[command(aliases = ["worklogs", "wl"])]
    Worklog {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: WorklogCommand,
    },
    Review {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: ReviewCommand,
    },
    Handoff {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: HandoffCommand,
    },
    #[command(about = "List the handoffs, like `handoff list`")]
    Handoffs {
        #[command(flatten)]
        scope: Scope,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long, help = "include the handoffs of done and cancelled tickets")]
        all: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(
        about = "End a session on a ticket with a handoff",
        long_about = "End a session on a ticket with a handoff.\n\nRecords the note with the branch, commit and pull request of the current folder. Refuses while that folder has uncommitted changes: commit first, or pass --allow-dirty to record the paths.\n\nWithout a note, pass --draft, --auto or --yes to build one from the checkout, the last handoff and the open children.\n\nUse it only for a ticket that stays open with work left."
    )]
    Stop {
        #[command(flatten)]
        scope: Scope,
        ticket: String,
        #[arg(
            help = "the note: state, next step, traps; or - for stdin",
            required_unless_present_any = ["draft", "auto", "yes"],
            conflicts_with_all = ["draft", "auto", "yes"]
        )]
        note: Option<String>,
        #[command(flatten)]
        drafting: Drafting,
        #[arg(
            long,
            help = "succeeded or failed; failed means the session could not finish its step"
        )]
        outcome: String,
        #[arg(
            long,
            help = "hand off with uncommitted changes and record their paths"
        )]
        allow_dirty: bool,
    },
    #[command(about = "Show where a ticket stands, or the whole project without a ticket")]
    Resume {
        #[command(flatten)]
        scope: Scope,
        ticket: Option<String>,
        #[arg(long, help = "a shorter text for a ticket", requires = "ticket")]
        compact: bool,
    },
    Search {
        #[command(flatten)]
        scope: Scope,
        query: String,
        #[arg(long, help = "search every project")]
        all: bool,
        #[arg(
            long,
            help = "only records that existed then and were not replaced; text is current"
        )]
        as_of: Option<String>,
        #[arg(long, value_delimiter = ',')]
        kind: Vec<String>,
        #[arg(long, value_delimiter = ',', help = "only rows with all of these tags")]
        tags: Vec<String>,
        #[command(flatten)]
        page: Page,
    },
    #[command(about = "Count the tags of tickets, plans, journal entries and docs")]
    Tags {
        #[command(flatten)]
        scope: Scope,
    },
    #[command(alias = "kb")]
    Knowledge {
        #[command(subcommand)]
        command: KnowledgeCommand,
    },
    Sync {
        #[command(subcommand)]
        command: SyncCommand,
    },
    #[command(alias = "guide")]
    Skills {
        #[command(subcommand)]
        command: Option<SkillsCommand>,
    },
    Decision {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: DecisionCommand,
    },
    Interview {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: InterviewCommand,
    },
    Feedback {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: FeedbackCommand,
    },
    Claim {
        #[command(flatten)]
        scope: Scope,
        ticket: String,
        #[arg(long, default_value_t = 30)]
        ttl_minutes: u64,
        #[arg(long)]
        session: Option<String>,
        #[arg(long)]
        force: bool,
    },
    Release {
        #[command(flatten)]
        scope: Scope,
        ticket: String,
    },
    Claims {
        #[command(flatten)]
        scope: Scope,
    },
    Note {
        #[command(flatten)]
        scope: Scope,
        body: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(long)]
        outcome: Option<String>,
        #[arg(long, requires = "ticket", conflicts_with_all = ["plan", "kind", "title", "tags", "outcome"])]
        resolve: bool,
    },
    Capture {
        #[command(subcommand)]
        command: CaptureCommand,
    },
    Hook {
        event: String,
    },
    Session {
        #[command(flatten)]
        scope: Scope,
        #[command(subcommand)]
        command: SessionCommand,
    },
}

#[derive(Subcommand)]
pub enum ProjectCommand {
    Create {
        name: String,
        #[arg(long, default_value = "")]
        description: String,
    },
    List {
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
    },
    #[command(alias = "get")]
    Show {
        project: String,
    },
    Rename {
        project: String,
        name: String,
    },
    #[command(about = "Update a project, leaving unset fields alone")]
    Update {
        project: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, help = "empty clears it")]
        description: Option<String>,
        #[arg(long, help = "refuse done without a passing verify run")]
        require_verify: bool,
        #[arg(long, conflicts_with = "require_verify")]
        no_require_verify: bool,
        #[arg(long, help = "what capture stores: off, metadata or full")]
        capture: Option<String>,
        #[arg(long)]
        archive: bool,
        #[arg(long)]
        unarchive: bool,
    },
    #[command(about = "Delete a project and everything under it")]
    Delete {
        project: String,
        #[arg(long, help = "confirm that everything under the project goes too")]
        yes: bool,
    },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive {
        project: String,
    },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive {
        project: String,
    },
    #[command(about = "Bring back a deleted record")]
    Restore {
        project: String,
    },
}

#[derive(Subcommand)]
pub enum TicketCommand {
    Create {
        title: String,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long, default_value = "medium")]
        priority: String,
        #[arg(long)]
        size: Option<u8>,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(long, default_value = "")]
        note: String,
        #[arg(long, default_value = "")]
        assignee: String,
        #[arg(long, help = "YYYY-MM-DD or RFC 3339")]
        due: Option<String>,
        #[arg(long, default_value = "")]
        external_ref: String,
        #[arg(long, help = "map, research, prototype, grilling or task")]
        wayfinder: Option<String>,
        #[arg(long, value_delimiter = ',', help = "tickets that block this one")]
        depends_on: Vec<String>,
        #[arg(long, help = "defaults to open")]
        status: Option<String>,
        #[arg(long, help = "derived from the title when omitted")]
        slug: Option<String>,
    },
    List {
        #[arg(long, value_delimiter = ',')]
        status: Vec<String>,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(short, long)]
        query: Option<String>,
        #[arg(long)]
        assignee: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        priority: Option<String>,
        #[arg(long, conflicts_with = "all", help = "only archived tickets")]
        archived: bool,
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(alias = "get")]
    Show {
        ticket: String,
    },
    Update {
        ticket: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        body: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        priority: Option<String>,
        #[arg(long)]
        size: Option<u8>,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        expect_updated_at: Option<String>,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Option<Vec<String>>,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long)]
        clear_parent: bool,
        #[arg(long)]
        clear_plan: bool,
        #[arg(long)]
        archive: bool,
        #[arg(long)]
        unarchive: bool,
        #[arg(long, help = "empty clears it")]
        assignee: Option<String>,
        #[arg(long, help = "YYYY-MM-DD or RFC 3339; empty clears it")]
        due: Option<String>,
        #[arg(long, help = "empty clears it")]
        external_ref: Option<String>,
        #[arg(
            long,
            help = "map, research, prototype, grilling or task; empty clears it"
        )]
        wayfinder: Option<String>,
        #[arg(
            long,
            value_delimiter = ',',
            help = "replaces the blockers; empty clears them"
        )]
        depends_on: Option<Vec<String>>,
        #[arg(
            long,
            value_name = "REASON",
            requires = "status",
            help = "set done past the verify gate and record why"
        )]
        force: Option<String>,
    },
    Resolve {
        ticket: String,
        answer: String,
        #[arg(long)]
        detail: Option<String>,
        #[arg(long, help = "close as cancelled: ruled out of scope")]
        cancel: bool,
        #[arg(
            long,
            value_name = "REASON",
            conflicts_with = "cancel",
            help = "close past the verify gate and record why"
        )]
        force: Option<String>,
    },
    Children {
        ticket: String,
        #[arg(long)]
        all: bool,
    },
    #[command(about = "List the children that can start: open, unblocked and unassigned")]
    Frontier {
        ticket: String,
    },
    #[command(about = "Show a ticket with its children, plans, docs and journal")]
    Brief {
        ticket: String,
        #[arg(long, default_value_t = 5, help = "how many journal entries to show")]
        recent_journal: usize,
    },
    History {
        ticket: String,
    },
    #[command(
        about = "Delete a ticket: its logs, handoffs and resolution go too, other records are detached"
    )]
    Delete {
        ticket: String,
    },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive {
        ticket: String,
    },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive {
        ticket: String,
    },
    #[command(about = "Bring back a deleted record")]
    Restore {
        ticket: String,
    },
}

#[derive(Subcommand)]
pub enum PlanCommand {
    Create {
        title: String,
        #[arg(long, default_value = "")]
        goal: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long, default_value = "draft")]
        status: String,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
    },
    List {
        #[arg(long, value_delimiter = ',')]
        status: Vec<String>,
        #[arg(long)]
        ticket: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(alias = "get")]
    Show { plan: String },
    #[command(about = "Update a plan, leaving unset fields alone")]
    Update {
        plan: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, help = "empty clears it")]
        goal: Option<String>,
        #[arg(long, help = "draft, active, done or abandoned")]
        status: Option<String>,
        #[arg(long, help = "move under this ticket; empty detaches it")]
        ticket: Option<String>,
        #[arg(long, value_delimiter = ',', help = "replaces the tags")]
        tags: Option<Vec<String>>,
    },
    #[command(about = "Delete a plan: its logs go too, other records are detached")]
    Delete { plan: String },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive { plan: String },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive { plan: String },
    #[command(about = "Bring back a deleted record")]
    Restore { plan: String },
}

#[derive(Subcommand)]
pub enum EntryCommand {
    #[command(alias = "write")]
    Create {
        title: String,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(long, help = "journal only; read from Git when omitted")]
        branch: Option<String>,
        #[arg(long, help = "journal only; read from gh when omitted")]
        pr: Option<String>,
        #[arg(long, help = "journal only")]
        external_ref: Option<String>,
        #[command(flatten)]
        classify: Classify,
    },
    List {
        #[arg(long)]
        ticket: Option<String>,
        #[arg(short, long)]
        query: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long, value_delimiter = ',', help = "only rows with all of these tags")]
        tags: Vec<String>,
        #[arg(long)]
        branch: Option<String>,
        #[arg(long)]
        external_ref: Option<String>,
        #[arg(long, help = "created on or after this date or RFC 3339 time")]
        since: Option<String>,
        #[arg(long, help = "created on or before this date or RFC 3339 time")]
        until: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(alias = "get")]
    Show { entry: String },
    Append {
        entry: String,
        #[arg(required_unless_present = "section_flag")]
        section: Option<String>,
        #[arg(long = "section", conflicts_with = "section", hide = true)]
        section_flag: Option<String>,
    },
    #[command(about = "Update an entry, leaving unset fields alone")]
    Update {
        entry: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, help = "replaces the body, or - for stdin")]
        body: Option<String>,
        #[arg(long, help = "move under this ticket; empty detaches it")]
        ticket: Option<String>,
        #[arg(long, value_delimiter = ',', help = "replaces the tags")]
        tags: Option<Vec<String>>,
        #[arg(long, help = "journal only; empty clears it")]
        branch: Option<String>,
        #[arg(long, help = "journal only; empty clears it")]
        pr: Option<String>,
        #[arg(long, help = "journal only; empty clears it")]
        external_ref: Option<String>,
        #[command(flatten)]
        classify: Classify,
    },
    #[command(about = "Delete an entry")]
    Delete { entry: String },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive { entry: String },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive { entry: String },
    #[command(about = "Bring back a deleted record")]
    Restore { entry: String },
}

#[derive(Subcommand)]
pub enum LogCommand {
    Write {
        body: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
    },
    List {
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(short, long)]
        query: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(about = "Delete a log")]
    Delete { log: String },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive { log: String },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive { log: String },
    #[command(about = "Bring back a deleted record")]
    Restore { log: String },
}

#[derive(Subcommand)]
pub enum HandoffCommand {
    Write {
        #[arg(long)]
        ticket: String,
        body: String,
        #[arg(long)]
        outcome: String,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
    },
    List {
        #[arg(long)]
        ticket: Option<String>,
        #[arg(
            long,
            help = "include the handoffs of done and cancelled tickets, and archived handoffs"
        )]
        all: bool,
        #[arg(long, conflicts_with = "all", help = "only archived handoffs")]
        archived: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive { handoff: String },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive { handoff: String },
}

#[derive(Args)]
pub struct Classify {
    #[arg(
        long,
        help = "fact, preference, decision, plan, procedure, learning, context or event"
    )]
    pub unit_type: Option<String>,
    #[arg(long, help = "0.1 to 1.0; search shows higher first")]
    pub importance: Option<String>,
}

#[derive(Args)]
pub struct KnowledgeFields {
    #[arg(long, help = "what was observed")]
    pub symptom: Option<String>,
    #[arg(long = "error", help = "error text, verbatim; repeat for each message")]
    pub errors: Option<Vec<String>>,
    #[arg(long, help = "why it happens")]
    pub cause: Option<String>,
    #[arg(long, help = "what resolves it")]
    pub fix: Option<String>,
    #[arg(long = "verify", help = "what proves the fix worked")]
    pub verification: Option<String>,
    #[arg(long, help = "where it was found: a URL or reference")]
    pub source: Option<String>,
}

#[derive(Subcommand)]
pub enum KnowledgeCommand {
    #[command(aliases = ["add", "new"])]
    Create {
        title: String,
        #[arg(long, help = "derived from the title when omitted")]
        slug: Option<String>,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[command(flatten)]
        fields: KnowledgeFields,
        #[command(flatten)]
        classify: Classify,
    },
    List {
        #[arg(long, value_delimiter = ',', help = "only rows with all of these tags")]
        tags: Vec<String>,
        #[arg(short, long)]
        query: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(alias = "get")]
    Show { note: String },
    #[command(about = "Update a note, leaving unset fields alone")]
    Update {
        note: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, help = "replaces the body, or - for stdin")]
        body: Option<String>,
        #[arg(long, value_delimiter = ',', help = "replaces the tags")]
        tags: Option<Vec<String>>,
        #[command(flatten)]
        fields: KnowledgeFields,
        #[command(flatten)]
        classify: Classify,
    },
    #[command(about = "Delete a note")]
    Delete { note: String },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive { note: String },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive { note: String },
    #[command(about = "Bring back a deleted record")]
    Restore { note: String },
}

#[derive(Subcommand)]
pub enum SyncCommand {
    Status,
    Init,
    Pull,
    Commit {
        #[arg(short, long)]
        message: String,
    },
    Push,
    Auto {
        #[arg(short, long)]
        message: Option<String>,
    },
}

#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum DecisionCommand {
    Propose {
        title: String,
        #[arg(long, default_value = "")]
        context: String,
        #[arg(long = "driver")]
        drivers: Vec<String>,
        #[arg(long = "option")]
        options: Vec<String>,
        #[arg(long)]
        chosen: Option<String>,
        #[arg(long)]
        outcome: Option<String>,
        #[arg(long)]
        why: Option<String>,
        #[arg(long = "positive")]
        positive: Vec<String>,
        #[arg(long = "negative")]
        negative: Vec<String>,
        #[arg(long = "link")]
        links: Vec<String>,
        #[arg(long)]
        issue: Option<String>,
        #[arg(long)]
        interview: Option<String>,
        #[arg(long)]
        question: Option<String>,
        #[arg(long)]
        created_by: Option<String>,
        #[arg(long)]
        slug: Option<String>,
    },
    FromInterview {
        interview: String,
        question: String,
        #[arg(long)]
        created_by: Option<String>,
    },
    Revise {
        number: u32,
        title: String,
        #[arg(long, default_value = "")]
        context: String,
        #[arg(long = "driver")]
        drivers: Vec<String>,
        #[arg(long = "option")]
        options: Vec<String>,
        #[arg(long)]
        chosen: Option<String>,
        #[arg(long)]
        outcome: Option<String>,
        #[arg(long)]
        why: Option<String>,
        #[arg(long = "positive")]
        positive: Vec<String>,
        #[arg(long = "negative")]
        negative: Vec<String>,
        #[arg(long = "link")]
        links: Vec<String>,
    },
    List {
        #[arg(long)]
        status: Option<String>,
        #[arg(short, long, help = "match the title")]
        query: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[command(flatten)]
        page: Page,
    },
    Show {
        number: u32,
    },
    Accept {
        number: u32,
    },
    Reject {
        number: u32,
    },
    Deprecate {
        number: u32,
    },
    Supersede {
        number: u32,
        #[arg(long)]
        by: u32,
    },
    #[command(about = "List every version of a decision, oldest first")]
    History {
        number: u32,
    },
    #[command(about = "Write every decision as MADR markdown with an index")]
    Export {
        #[arg(
            long,
            help = "defaults to docs/adr at the root of the current Git repository"
        )]
        dir: Option<PathBuf>,
    },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive {
        number: u32,
    },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive {
        number: u32,
    },
}

#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum InterviewCommand {
    Create {
        topic: String,
        #[arg(long)]
        issue: Option<String>,
        #[arg(long)]
        created_by: Option<String>,
    },
    List {
        #[arg(long)]
        status: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[command(flatten)]
        page: Page,
    },
    Show {
        interview: String,
    },
    AddQuestion {
        interview: String,
        title: String,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long = "option")]
        options: Vec<String>,
        #[arg(long = "dep")]
        deps: Vec<String>,
        #[arg(long)]
        round: Option<u32>,
    },
    Answer {
        interview: String,
        question: String,
        #[arg(long)]
        option: Option<String>,
        #[arg(long)]
        text: Option<String>,
    },
    Skip {
        interview: String,
        question: String,
    },
    Complete {
        interview: String,
    },
    History {
        interview: String,
    },
    #[command(about = "List the user's answers, skips and messages that are not handled yet")]
    Pending {
        interview: String,
    },
    #[command(about = "Apply a JSON patch from stdin: questions, terms, replies and agent.handled")]
    Patch {
        interview: String,
    },
    #[command(
        about = "Close the interview and propose its decisions. Resolves a research, prototype or grilling ticket, and leaves any other ticket open"
    )]
    Finish {
        interview: String,
        answer: String,
        #[arg(long, help = "the design doc, kept on the ticket, or - for stdin")]
        doc: String,
        #[arg(long)]
        created_by: Option<String>,
    },
    Term {
        interview: String,
        term: String,
        definition: String,
        #[arg(long = "avoid")]
        avoid: Vec<String>,
    },
    Recommend {
        interview: String,
        question: String,
        #[arg(long)]
        option: String,
        #[arg(long, default_value = "")]
        why: String,
    },
    Message {
        interview: String,
        question: String,
        text: String,
        #[arg(long, default_value = "agent")]
        role: String,
    },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive {
        interview: String,
    },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive {
        interview: String,
    },
}

#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum FeedbackCommand {
    Create {
        content: Option<String>,
        #[arg(long, default_value = "doc")]
        kind: String,
        #[arg(long, default_value = "/")]
        page: String,
        #[arg(long, default_value = "")]
        host: String,
        #[arg(long, default_value = "")]
        widget_id: String,
        #[arg(long, default_value = "")]
        xpath: String,
        #[arg(long, default_value_t = 0.0)]
        x: f64,
        #[arg(long, default_value_t = 0.0)]
        y: f64,
        #[arg(long)]
        issue: Option<String>,
        #[arg(long)]
        author: Option<String>,
    },
    List {
        #[arg(long)]
        status: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[command(flatten)]
        page: Page,
    },
    Show {
        feedback: String,
    },
    Message {
        feedback: String,
        content: String,
        #[arg(long)]
        author: Option<String>,
    },
    Correction {
        feedback: String,
        content: String,
        #[arg(long)]
        author: Option<String>,
    },
    CorrectionResolve {
        feedback: String,
        correction: String,
    },
    Resolve {
        feedback: String,
    },
    Dismiss {
        feedback: String,
    },
    #[command(about = "Archive: hide from lists until unarchived")]
    Archive {
        feedback: String,
    },
    #[command(about = "Bring an archived record back to the lists")]
    Unarchive {
        feedback: String,
    },
}

#[derive(Args)]
pub struct Evidence {
    #[arg(
        long,
        requires_all = ["passed", "failed"],
        help = "id of the folio-verify run that this log reports"
    )]
    pub run_id: Option<String>,
    #[arg(long, requires = "run_id", help = "checks that passed in that run")]
    pub passed: Option<u32>,
    #[arg(long, requires = "run_id", help = "checks that failed in that run")]
    pub failed: Option<u32>,
    #[arg(
        long,
        requires = "run_id",
        help = "result of each check that run covered, such as types=pass,test=fail"
    )]
    pub checks: Option<String>,
    #[arg(
        long,
        requires = "run_id",
        help = "when that run ended, such as 2026-01-31T09:30:00Z, for a log written later"
    )]
    pub ran_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Args)]
pub struct Drafting {
    #[arg(
        long,
        group = "mode",
        help = "print a handoff built from local evidence"
    )]
    pub draft: bool,
    #[arg(
        long,
        group = "mode",
        help = "write that draft, marked as a draft, even with uncommitted changes"
    )]
    pub auto: bool,
    #[arg(long, group = "mode", help = "write that draft as a finished handoff")]
    pub yes: bool,
    #[arg(
        long,
        requires = "mode",
        conflicts_with = "note",
        help = "add the last message of this Claude transcript to the draft"
    )]
    pub from: Option<PathBuf>,
}

#[derive(Clone, Copy, clap::ValueEnum, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Claude,
    Codex,
}

impl Agent {
    pub fn as_str(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
        }
    }
}

#[derive(Subcommand)]
pub enum CaptureCommand {
    #[command(flatten)]
    Action(CaptureAction),
    #[command(about = "Take a hook event: a Claude payload, or a normalized observation")]
    Hook {
        #[arg(required_unless_present = "observed", conflicts_with = "observed")]
        event: Option<String>,
        #[arg(
            long = "event",
            help = "the lifecycle event of a normalized observation"
        )]
        observed: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum CaptureAction {
    Import {
        path: Option<PathBuf>,
        #[arg(
            long,
            default_value = "claude",
            help = "agent whose transcripts to read"
        )]
        source: Agent,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(long, value_parser = days, help = "only transcripts changed in the last days, such as 30d")]
        since: Option<u32>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        with_thinking: bool,
        #[arg(long)]
        force: bool,
    },
    Watch {
        path: Option<PathBuf>,
        #[arg(
            long,
            default_value = "claude",
            help = "agent whose transcripts to read"
        )]
        source: Agent,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(long, default_value = "2s", value_parser = seconds)]
        interval: u64,
        #[arg(long)]
        once: bool,
        #[arg(long)]
        with_thinking: bool,
    },
    Prune {
        #[arg(long, default_value_t = 90)]
        before_days: u64,
        #[arg(long)]
        dry_run: bool,
    },
    Status,
}

#[derive(Subcommand)]
pub enum SessionCommand {
    #[command(about = "Bind this checkout to a ticket and print its compact resume")]
    Start {
        #[arg(long)]
        ticket: Option<String>,
    },
    #[command(about = "Forget the ticket bound to this checkout")]
    End,
    List {
        #[arg(long, help = "list the sessions of every project")]
        all: bool,
        #[arg(long)]
        live: bool,
    },
    Show {
        session: String,
    },
    Attach {
        session: String,
        ticket: String,
    },
    Summarize {
        session: String,
        #[arg(long)]
        handoff: bool,
        #[arg(long)]
        outcome: Option<String>,
    },
    Snapshot {
        session: String,
    },
    Blob {
        session: String,
        blob: String,
    },
}

#[derive(Subcommand)]
pub enum CrystalCommand {
    #[command(about = "Write a crystal as proposed, for a human to confirm or dismiss")]
    Propose {
        title: String,
        #[arg(long, help = "text, or - for stdin")]
        body: String,
        #[arg(
            long = "source",
            required = true,
            help = "doc, journal or ADR-n; repeat"
        )]
        sources: Vec<String>,
    },
    List,
    Confirm {
        crystal: String,
    },
    Dismiss {
        crystal: String,
    },
}

#[derive(Subcommand)]
pub enum RuleCommand {
    #[command(about = "List the rules that came with an import and are not in use")]
    Held,
    #[command(about = "Put a held rule in use; agents read it from then on")]
    Accept { doc: String },
}

#[derive(Subcommand)]
pub enum LinkCommand {
    #[command(about = "FROM replaces, enriches, confirms or challenges TO")]
    Add {
        from: String,
        kind: String,
        to: String,
        #[arg(long, default_value = "")]
        reason: String,
    },
    List {
        record: String,
    },
}

#[derive(Subcommand)]
pub enum IntegrationsCommand {
    List,
}

#[derive(Subcommand)]
pub enum SkillsCommand {
    #[command(about = "Print the agent guide")]
    Get {
        #[arg(long, help = "behavior prints how an agent should use folio")]
        reference: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum WorklogCommand {
    Write {
        #[arg(required_unless_present = "body_flag")]
        body: Option<String>,
        #[arg(long = "body", conflicts_with = "body", hide = true)]
        body_flag: Option<String>,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[command(flatten)]
        evidence: Evidence,
    },
    #[command(about = "List the logs of a ticket or plan, like `log list`")]
    List {
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(short, long)]
        query: Option<String>,
        #[command(flatten)]
        archive: ArchiveFlags,
        #[arg(long, help = "only deleted records, which purge removes for good")]
        deleted: bool,
        #[command(flatten)]
        page: Page,
    },
    #[command(about = "Keep the complete output of a check in a compressed file beside its log")]
    Attach {
        log: String,
        #[arg(help = "the output, or - for stdin")]
        output: String,
        #[arg(long, help = "the check, such as test or apps/web:test")]
        check: String,
    },
    #[command(about = "Delete a log")]
    Delete { log: String },
}

#[derive(Subcommand)]
pub enum ReviewCommand {
    Import {
        #[arg(long)]
        ticket: String,
        #[arg(long)]
        review: Option<String>,
        #[arg(long)]
        all: bool,
    },
}

fn days(value: &str) -> Result<u32, String> {
    value
        .strip_suffix('d')
        .and_then(|number| number.parse().ok())
        .ok_or_else(|| "give a number of days, such as 30d".to_string())
}

fn seconds(value: &str) -> Result<u64, String> {
    value
        .strip_suffix('s')
        .unwrap_or(value)
        .parse()
        .ok()
        .filter(|seconds| *seconds > 0)
        .ok_or_else(|| "give a number of seconds above zero, such as 1s".to_string())
}
