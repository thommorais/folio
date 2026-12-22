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
    },
    Status,
    Stats,
    Doctor,
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
    Ticket {
        #[command(subcommand)]
        command: TicketCommand,
    },
    Plan {
        #[command(subcommand)]
        command: PlanCommand,
    },
    Doc {
        #[command(subcommand)]
        command: EntryCommand,
    },
    Journal {
        #[command(subcommand)]
        command: EntryCommand,
    },
    Log {
        #[command(subcommand)]
        command: LogCommand,
    },
    Worklog {
        #[command(subcommand)]
        command: WorklogCommand,
    },
    Review {
        #[command(subcommand)]
        command: ReviewCommand,
    },
    Handoff {
        #[command(subcommand)]
        command: HandoffCommand,
    },
    Resume {
        project: String,
        ticket: String,
        #[arg(long)]
        compact: bool,
    },
    Search {
        query: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long, value_delimiter = ',')]
        kind: Vec<String>,
        #[arg(long, value_delimiter = ',', help = "only rows with all of these tags")]
        tags: Vec<String>,
        #[command(flatten)]
        page: Page,
    },
    #[command(about = "Count the tags of tickets, plans, journal entries and docs")]
    Tags {
        #[arg(long)]
        project: String,
    },
    Knowledge {
        #[command(subcommand)]
        command: KnowledgeCommand,
    },
    Sync {
        #[command(subcommand)]
        command: SyncCommand,
    },
    #[command(alias = "guide")]
    Skills,
    Migrate {
        #[command(subcommand)]
        command: MigrateCommand,
    },
    Decision {
        #[command(subcommand)]
        command: DecisionCommand,
    },
    Interview {
        #[command(subcommand)]
        command: InterviewCommand,
    },
    Feedback {
        #[command(subcommand)]
        command: FeedbackCommand,
    },
    Claim {
        ticket: String,
        #[arg(long)]
        project: String,
        #[arg(long, default_value_t = 30)]
        ttl_minutes: u64,
        #[arg(long)]
        session: Option<String>,
        #[arg(long)]
        force: bool,
    },
    Release {
        ticket: String,
        #[arg(long)]
        project: String,
    },
    Claims {
        #[arg(long)]
        project: String,
    },
    Note {
        body: String,
        #[arg(long)]
        project: String,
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
    },
    Capture {
        #[command(subcommand)]
        command: CaptureCommand,
    },
    Session {
        #[command(subcommand)]
        command: SessionCommand,
    },
}

#[derive(Subcommand)]
pub enum MigrateCommand {
    #[command(name = "pocketbase")]
    PocketBase {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum ProjectCommand {
    Create {
        name: String,
        #[arg(long, default_value = "")]
        description: String,
    },
    List,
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
}

#[derive(Subcommand)]
pub enum TicketCommand {
    Create {
        title: String,
        #[arg(long)]
        project: String,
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
        #[arg(long)]
        project: String,
        #[arg(long, value_delimiter = ',')]
        status: Vec<String>,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        assignee: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        priority: Option<String>,
        #[arg(long, conflicts_with = "all", help = "only archived tickets")]
        archived: bool,
        #[command(flatten)]
        page: Page,
    },
    Show {
        project: String,
        ticket: String,
    },
    Update {
        project: String,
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
    },
    Resolve {
        project: String,
        ticket: String,
        answer: String,
        #[arg(long)]
        detail: Option<String>,
        #[arg(long, help = "close as cancelled: ruled out of scope")]
        cancel: bool,
    },
    Children {
        project: String,
        ticket: String,
        #[arg(long)]
        all: bool,
    },
    #[command(about = "List the children that can start: open, unblocked and unassigned")]
    Frontier {
        project: String,
        ticket: String,
    },
    History {
        project: String,
        ticket: String,
    },
    #[command(
        about = "Delete a ticket: its logs, handoffs and resolution go too, other records are detached"
    )]
    Delete {
        project: String,
        ticket: String,
    },
}

#[derive(Subcommand)]
pub enum PlanCommand {
    Create {
        title: String,
        #[arg(long)]
        project: String,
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
        #[arg(long)]
        project: String,
        #[arg(long, value_delimiter = ',')]
        status: Vec<String>,
        #[arg(long)]
        ticket: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    Show {
        project: String,
        plan: String,
    },
    #[command(about = "Update a plan, leaving unset fields alone")]
    Update {
        project: String,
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
    Delete {
        project: String,
        plan: String,
    },
}

#[derive(Subcommand)]
pub enum EntryCommand {
    Create {
        title: String,
        #[arg(long)]
        project: String,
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
    },
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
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
        page: Page,
    },
    Show {
        project: String,
        entry: String,
    },
    Append {
        project: String,
        entry: String,
        section: String,
    },
    #[command(about = "Update an entry, leaving unset fields alone")]
    Update {
        project: String,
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
    },
    #[command(about = "Delete an entry")]
    Delete {
        project: String,
        entry: String,
    },
}

#[derive(Subcommand)]
pub enum LogCommand {
    Write {
        body: String,
        #[arg(long)]
        project: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
    },
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long)]
        query: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    #[command(about = "Delete a log")]
    Delete { project: String, log: String },
}

#[derive(Subcommand)]
pub enum HandoffCommand {
    Write {
        #[arg(long)]
        project: String,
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
        project: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long, help = "include the handoffs of done and cancelled tickets")]
        all: bool,
        #[command(flatten)]
        page: Page,
    },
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
    Create {
        title: String,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[command(flatten)]
        fields: KnowledgeFields,
    },
    List {
        #[arg(long, value_delimiter = ',', help = "only rows with all of these tags")]
        tags: Vec<String>,
        #[arg(long)]
        query: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    Show {
        note: String,
    },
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
    },
    #[command(about = "Delete a note")]
    Delete {
        note: String,
    },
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
        #[arg(long)]
        project: String,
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
        project: String,
        interview: String,
        question: String,
        #[arg(long)]
        created_by: Option<String>,
    },
    Revise {
        project: String,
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
        project: String,
        #[arg(long)]
        status: Option<String>,
        #[arg(long, help = "match the title")]
        query: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    Show {
        project: String,
        number: u32,
    },
    Accept {
        project: String,
        number: u32,
    },
    Reject {
        project: String,
        number: u32,
    },
    Deprecate {
        project: String,
        number: u32,
    },
    Supersede {
        project: String,
        number: u32,
        #[arg(long)]
        by: u32,
    },
    #[command(about = "List every version of a decision, oldest first")]
    History {
        project: String,
        number: u32,
    },
    #[command(about = "Write every decision as MADR markdown with an index")]
    Export {
        project: String,
        #[arg(
            long,
            help = "defaults to docs/adr at the root of the current Git repository"
        )]
        dir: Option<PathBuf>,
    },
}

#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum InterviewCommand {
    Create {
        topic: String,
        #[arg(long)]
        project: String,
        #[arg(long)]
        issue: Option<String>,
        #[arg(long)]
        created_by: Option<String>,
    },
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        status: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    Show {
        project: String,
        interview: String,
    },
    AddQuestion {
        project: String,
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
        project: String,
        interview: String,
        question: String,
        #[arg(long)]
        option: Option<String>,
        #[arg(long)]
        text: Option<String>,
    },
    Skip {
        project: String,
        interview: String,
        question: String,
    },
    Complete {
        project: String,
        interview: String,
    },
    History {
        project: String,
        interview: String,
    },
    #[command(about = "List the user's answers, skips and messages that are not handled yet")]
    Pending {
        project: String,
        interview: String,
    },
    #[command(about = "Apply a JSON patch from stdin: questions, terms, replies and agent.handled")]
    Patch {
        project: String,
        interview: String,
    },
    #[command(about = "Close the interview, resolve its ticket and propose its decisions")]
    Finish {
        project: String,
        interview: String,
        answer: String,
        #[arg(long, help = "the design doc, kept as the resolution, or - for stdin")]
        doc: String,
        #[arg(long)]
        created_by: Option<String>,
    },
    Term {
        project: String,
        interview: String,
        term: String,
        definition: String,
        #[arg(long = "avoid")]
        avoid: Vec<String>,
    },
    Recommend {
        project: String,
        interview: String,
        question: String,
        #[arg(long)]
        option: String,
        #[arg(long, default_value = "")]
        why: String,
    },
    Message {
        project: String,
        interview: String,
        question: String,
        text: String,
        #[arg(long, default_value = "agent")]
        role: String,
    },
}

#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum FeedbackCommand {
    Create {
        project: String,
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
        project: String,
        #[arg(long)]
        status: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    Show {
        project: String,
        feedback: String,
    },
    Message {
        project: String,
        feedback: String,
        content: String,
        #[arg(long)]
        author: Option<String>,
    },
    Correction {
        project: String,
        feedback: String,
        content: String,
        #[arg(long)]
        author: Option<String>,
    },
    CorrectionResolve {
        project: String,
        feedback: String,
        correction: String,
    },
    Resolve {
        project: String,
        feedback: String,
    },
    Dismiss {
        project: String,
        feedback: String,
    },
}

#[derive(Subcommand)]
pub enum CaptureCommand {
    Import {
        path: Option<PathBuf>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        with_thinking: bool,
        #[arg(long)]
        force: bool,
    },
    Watch {
        path: Option<PathBuf>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long, default_value_t = 2)]
        interval: u64,
        #[arg(long)]
        once: bool,
        #[arg(long)]
        with_thinking: bool,
    },
    Hook {
        event: String,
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
    List {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        live: bool,
    },
    Show {
        project: String,
        session: String,
    },
    Attach {
        project: String,
        session: String,
        ticket: String,
    },
    Summarize {
        project: String,
        session: String,
        #[arg(long)]
        handoff: bool,
        #[arg(long)]
        outcome: Option<String>,
    },
    Snapshot {
        project: String,
        session: String,
    },
    Blob {
        project: String,
        session: String,
        blob: String,
    },
}

#[derive(Subcommand)]
pub enum WorklogCommand {
    Write {
        body: String,
        #[arg(long)]
        ticket: Option<String>,
        #[arg(long)]
        plan: Option<String>,
        #[arg(long)]
        project: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ReviewCommand {
    Import {
        #[arg(long)]
        project: String,
        #[arg(long)]
        ticket: String,
        #[arg(long)]
        review: Option<String>,
        #[arg(long)]
        all: bool,
    },
}
