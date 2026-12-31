use std::collections::BTreeMap;
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use folio_application::ports::{
    RelationStore,
    ClaimStore, DecisionStore, EntryStore, FeedbackStore, InterviewEventStore, InterviewStore,
    KnowledgeStore, PlanStore, ProjectStore, SessionBlobStore, SessionEventStore, SessionStore,
    TicketEventStore, TicketStore, WorkspaceInfo, WorkspaceStore,
};
use folio_domain::relation::{Relation, RelationKind};
use folio_domain::{
    CLAUDE_CODE, Claim, Decision, DomainError, DomainResult, Entry, EntryKind, Feedback, Id,
    Interview, InterviewEvent, Knowledge, Plan, Project, Session, SessionActor, SessionEvent,
    SessionEventKind, Slug, Ticket, TicketEvent, TicketEventKind, session_storage_key,
};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::frontmatter::{Frontmatter, SCHEMA_VERSION};

#[derive(Clone, Debug)]
pub struct MarkdownStore {
    root: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct WorkspaceFile {
    workspace: WorkspaceSection,
}

#[derive(Serialize, Deserialize)]
struct WorkspaceSection {
    schema: u32,
    name: String,
}

impl MarkdownStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn projects_root(&self) -> PathBuf {
        self.root.join("projects")
    }

    fn knowledge_root(&self) -> PathBuf {
        self.root.join("knowledge")
    }

    fn workspace_path(&self) -> PathBuf {
        self.root.join("folio.toml")
    }

    fn project_dir(&self, slug: &Slug) -> PathBuf {
        self.projects_root().join(slug.as_str())
    }

    fn project_file(&self, slug: &Slug) -> PathBuf {
        self.project_dir(slug).join("project.md")
    }

    fn tickets_dir(&self, project: &Path) -> PathBuf {
        project.join("tickets")
    }

    fn plans_dir(&self, project: &Path) -> PathBuf {
        project.join("plans")
    }

    fn entries_dir(&self, project: &Path) -> PathBuf {
        project.join("entries")
    }

    fn interviews_dir(&self, project: &Path) -> PathBuf {
        project.join("interviews")
    }

    fn feedback_dir(&self, project: &Path) -> PathBuf {
        project.join("feedback")
    }

    fn sessions_dir(&self, project: &Path) -> PathBuf {
        project.join("sessions")
    }

    fn session_path(&self, project: &Path, session: &Session) -> PathBuf {
        self.sessions_dir(project)
            .join(format!("{}.md", session_name(project, session)))
    }

    fn decisions_dir(&self, project: &Path) -> PathBuf {
        project.join("decisions")
    }

    fn decision_path(&self, project: &Path, number: u32) -> PathBuf {
        self.decisions_dir(project)
            .join(format!("ADR-{number:04}.md"))
    }

    fn decision_versions_dir(&self, project: &Path, number: u32) -> PathBuf {
        project
            .join("decision-versions")
            .join(format!("ADR-{number:04}"))
    }

    fn entry_kind_dir(&self, project: &Path, kind: EntryKind) -> PathBuf {
        self.entries_dir(project).join(kind.folder())
    }

    fn project_dir_by_id(&self, id: &Id) -> DomainResult<PathBuf> {
        let projects = self.projects_root();
        if !projects.exists() {
            return Err(DomainError::NotFound(format!("project {id}")));
        }
        for entry in fs::read_dir(&projects).map_err(io_error)? {
            let entry = entry.map_err(io_error)?;
            if !entry.file_type().map_err(io_error)?.is_dir() {
                continue;
            }
            let path = entry.path().join("project.md");
            if !path.exists() {
                continue;
            }
            let (frontmatter, _) = read_record(&path)?;
            if frontmatter.id == id.as_str() {
                return Ok(entry.path());
            }
        }
        Err(DomainError::NotFound(format!("project {id}")))
    }

    fn entry_path(&self, project: &Path, entry: &Entry) -> PathBuf {
        let name = match entry.kind {
            EntryKind::Journal | EntryKind::Doc => entry
                .slug
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_else(|| entry.id.to_string()),
            EntryKind::Log | EntryKind::Handoff | EntryKind::Resolution => entry.id.to_string(),
        };
        self.entry_kind_dir(project, entry.kind)
            .join(format!("{name}.md"))
    }

    fn write_frontmatter(
        &self,
        path: &Path,
        frontmatter: &Frontmatter,
        body: &str,
    ) -> DomainResult<()> {
        let mut yaml = serde_yaml_ng::to_string(frontmatter).map_err(yaml_error)?;
        if !yaml.ends_with('\n') {
            yaml.push('\n');
        }
        let content = if body.trim().is_empty() {
            format!("---\n{yaml}---\n")
        } else {
            format!("---\n{yaml}---\n\n{}\n", body.trim_end())
        };
        write_atomic(path, &content)
    }

    fn list_records(&self, root: &Path) -> DomainResult<Vec<(PathBuf, Frontmatter, String)>> {
        if !root.exists() {
            return Ok(Vec::new());
        }
        let mut records = Vec::new();
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file() {
                continue;
            }
            if entry.path().extension().and_then(|value| value.to_str()) != Some("md") {
                continue;
            }
            let text = fs::read_to_string(entry.path()).map_err(io_error)?;
            if !text.starts_with("---") {
                continue;
            }
            let (frontmatter, body) = parse_record(&text)?;
            records.push((entry.path().to_path_buf(), frontmatter, body));
        }
        Ok(records)
    }
}

impl WorkspaceStore for MarkdownStore {
    fn init(&self, name: &str) -> DomainResult<WorkspaceInfo> {
        let path = self.workspace_path();
        if path.exists() {
            return self.info();
        }
        let name = name.trim();
        let name = if name.is_empty() { "folio" } else { name };
        fs::create_dir_all(self.projects_root()).map_err(io_error)?;
        fs::create_dir_all(self.knowledge_root()).map_err(io_error)?;
        let file = WorkspaceFile {
            workspace: WorkspaceSection {
                schema: SCHEMA_VERSION,
                name: name.to_string(),
            },
        };
        let text = toml::to_string_pretty(&file)
            .map_err(|error| DomainError::Storage(error.to_string()))?;
        write_atomic(&path, &text)?;
        Ok(WorkspaceInfo {
            name: name.to_string(),
            schema: SCHEMA_VERSION,
        })
    }

    fn info(&self) -> DomainResult<WorkspaceInfo> {
        let text = fs::read_to_string(self.workspace_path()).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                DomainError::NotFound("folio.toml".to_string())
            } else {
                io_error(error)
            }
        })?;
        let file: WorkspaceFile =
            toml::from_str(&text).map_err(|error| DomainError::Storage(error.to_string()))?;
        Ok(WorkspaceInfo {
            name: file.workspace.name,
            schema: file.workspace.schema,
        })
    }
}

impl ProjectStore for MarkdownStore {
    fn put(&self, project: &Project) -> DomainResult<()> {
        self.write_frontmatter(
            &self.project_file(&project.slug),
            &Frontmatter::project(project),
            "",
        )
    }

    fn get(&self, id: &Id) -> DomainResult<Project> {
        let dir = self.project_dir_by_id(id)?;
        let (frontmatter, _) = read_record(&dir.join("project.md"))?;
        frontmatter.into_project()
    }

    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Project>> {
        let path = self.project_file(slug);
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, _) = read_record(&path)?;
        Ok(Some(frontmatter.into_project()?))
    }

    fn list(&self) -> DomainResult<Vec<Project>> {
        let records = self.list_records(&self.projects_root())?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "project")
            .map(|(_, frontmatter, _)| frontmatter.into_project())
            .collect()
    }

    fn delete(&self, project: &Project) -> DomainResult<()> {
        let dir = self.project_dir_by_id(&project.id)?;
        fs::remove_dir_all(dir).map_err(io_error)
    }
}

impl TicketStore for MarkdownStore {
    fn put(&self, ticket: &Ticket) -> DomainResult<()> {
        let project = self.project_dir_by_id(&ticket.project_id)?;
        let path = self
            .tickets_dir(&project)
            .join(format!("{}.md", ticket.slug));
        self.write_frontmatter(&path, &Frontmatter::ticket(ticket), &ticket.body)
    }

    fn get(&self, id: &Id) -> DomainResult<Ticket> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, body) in records {
            if frontmatter.kind == "ticket" && frontmatter.id == id.as_str() {
                return frontmatter.into_ticket(body);
            }
        }
        Err(DomainError::NotFound(format!("ticket {id}")))
    }

    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Ticket>> {
        let dir = self.project_dir_by_id(project)?;
        let path = self.tickets_dir(&dir).join(format!("{slug}.md"));
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, body) = read_record(&path)?;
        Ok(Some(frontmatter.into_ticket(body)?))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Ticket>> {
        let dir = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.tickets_dir(&dir))?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "ticket")
            .map(|(_, frontmatter, body)| frontmatter.into_ticket(body))
            .collect()
    }

    fn delete(&self, ticket: &Ticket) -> DomainResult<()> {
        let project = self.project_dir_by_id(&ticket.project_id)?;
        remove_record(
            &self
                .tickets_dir(&project)
                .join(format!("{}.md", ticket.slug)),
        )
    }
}

impl PlanStore for MarkdownStore {
    fn put(&self, plan: &Plan) -> DomainResult<()> {
        let project = self.project_dir_by_id(&plan.project_id)?;
        let path = self.plans_dir(&project).join(format!("{}.md", plan.slug));
        self.write_frontmatter(&path, &Frontmatter::plan(plan), "")
    }

    fn get(&self, id: &Id) -> DomainResult<Plan> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, _) in records {
            if frontmatter.kind == "plan" && frontmatter.id == id.as_str() {
                return frontmatter.into_plan();
            }
        }
        Err(DomainError::NotFound(format!("plan {id}")))
    }

    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Plan>> {
        let dir = self.project_dir_by_id(project)?;
        let path = self.plans_dir(&dir).join(format!("{slug}.md"));
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, _) = read_record(&path)?;
        Ok(Some(frontmatter.into_plan()?))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Plan>> {
        let dir = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.plans_dir(&dir))?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "plan")
            .map(|(_, frontmatter, _)| frontmatter.into_plan())
            .collect()
    }

    fn delete(&self, plan: &Plan) -> DomainResult<()> {
        let project = self.project_dir_by_id(&plan.project_id)?;
        remove_record(&self.plans_dir(&project).join(format!("{}.md", plan.slug)))
    }
}

impl EntryStore for MarkdownStore {
    fn put(&self, entry: &Entry) -> DomainResult<()> {
        let project = self.project_dir_by_id(&entry.project_id)?;
        let path = self.entry_path(&project, entry);
        self.write_frontmatter(&path, &Frontmatter::entry(entry), &entry.body)
    }

    fn get(&self, id: &Id) -> DomainResult<Entry> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, body) in records {
            if frontmatter.id == id.as_str() && EntryKind::parse(&frontmatter.kind).is_ok() {
                return frontmatter.into_entry(body);
            }
        }
        Err(DomainError::NotFound(format!("entry {id}")))
    }

    fn by_slug(&self, project: &Id, kind: EntryKind, slug: &Slug) -> DomainResult<Option<Entry>> {
        if !kind.is_addressable() {
            return Ok(None);
        }
        let dir = self.project_dir_by_id(project)?;
        let path = self.entry_kind_dir(&dir, kind).join(format!("{slug}.md"));
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, body) = read_record(&path)?;
        Ok(Some(frontmatter.into_entry(body)?))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Entry>> {
        let dir = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.entries_dir(&dir))?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| EntryKind::parse(&frontmatter.kind).is_ok())
            .map(|(_, frontmatter, body)| frontmatter.into_entry(body))
            .collect()
    }

    fn delete(&self, entry: &Entry) -> DomainResult<()> {
        let project = self.project_dir_by_id(&entry.project_id)?;
        remove_record(&self.entry_path(&project, entry))
    }
}

impl KnowledgeStore for MarkdownStore {
    fn put(&self, knowledge: &Knowledge) -> DomainResult<()> {
        let path = self.knowledge_root().join(format!("{}.md", knowledge.slug));
        self.write_frontmatter(&path, &Frontmatter::knowledge(knowledge), &knowledge.body)
    }

    fn get(&self, id: &Id) -> DomainResult<Knowledge> {
        let records = self.list_records(&self.knowledge_root())?;
        for (_, frontmatter, body) in records {
            if frontmatter.kind == "knowledge" && frontmatter.id == id.as_str() {
                return frontmatter.into_knowledge(body);
            }
        }
        Err(DomainError::NotFound(format!("knowledge {id}")))
    }

    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Knowledge>> {
        let path = self.knowledge_root().join(format!("{slug}.md"));
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, body) = read_record(&path)?;
        Ok(Some(frontmatter.into_knowledge(body)?))
    }

    fn list(&self) -> DomainResult<Vec<Knowledge>> {
        let records = self.list_records(&self.knowledge_root())?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "knowledge")
            .map(|(_, frontmatter, body)| frontmatter.into_knowledge(body))
            .collect()
    }

    fn delete(&self, knowledge: &Knowledge) -> DomainResult<()> {
        remove_record(&self.knowledge_root().join(format!("{}.md", knowledge.slug)))
    }
}

fn remove_record(path: &Path) -> DomainResult<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(io_error(error)),
        _ => Ok(()),
    }
}

pub fn check_project_folder(folder: &Path, workspace: &Path) -> DomainResult<()> {
    let manifest = folder.join("project.md");
    let (project, _) = read_record(&manifest)?;
    let refuse = |path: &Path, reason: &str| {
        Err(DomainError::Invalid {
            field: "import",
            reason: format!("{}: {reason}", path.display()),
        })
    };
    if project.kind != "project" || !is_plain(&project.id) {
        return refuse(&manifest, "not a project record");
    }
    let mut used = record_ids(&workspace.join("projects"))?;
    used.extend(record_ids(&workspace.join("knowledge"))?);
    for entry in WalkDir::new(folder) {
        let entry = entry.map_err(|error| DomainError::Storage(error.to_string()))?;
        let path = entry.path();
        if !entry.file_type().is_file() || path == manifest {
            continue;
        }
        let extension = path.extension().and_then(|value| value.to_str());
        if extension == Some("json") && path.parent() == Some(&folder.join("relations")) {
            parse_relation(&fs::read_to_string(path).map_err(io_error)?)?;
        }
        if extension != Some("md") {
            continue;
        }
        let text = fs::read_to_string(path).map_err(io_error)?;
        if !text.starts_with("---") {
            continue;
        }
        let (record, _) = parse_record(&text)?;
        if record.kind == "project" {
            return refuse(path, "a second project record");
        }
        if !is_plain(&record.id) {
            return refuse(path, "its id is not a plain name");
        }
        let version = path
            .parent()
            .and_then(Path::parent)
            .is_some_and(|folder| folder.ends_with("decisions"));
        if !version && !used.insert(record.id.clone()) {
            return refuse(path, "its id is already in use");
        }
        if record.project.as_ref().is_some_and(|id| id != &project.id) {
            return refuse(path, "it belongs to another project");
        }
    }
    Ok(())
}

fn record_ids(folder: &Path) -> DomainResult<HashSet<String>> {
    let mut ids = HashSet::new();
    for entry in WalkDir::new(folder).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if !entry.file_type().is_file()
            || path.extension().and_then(|value| value.to_str()) != Some("md")
        {
            continue;
        }
        let text = fs::read_to_string(path).map_err(io_error)?;
        if text.starts_with("---")
            && let Ok((record, _)) = parse_record(&text)
        {
            ids.insert(record.id);
        }
    }
    Ok(ids)
}

fn is_plain(id: &str) -> bool {
    !id.is_empty() && session_storage_key(CLAUDE_CODE, id) == id
}

fn read_record(path: &Path) -> DomainResult<(Frontmatter, String)> {
    let text = fs::read_to_string(path).map_err(io_error)?;
    parse_record(&text)
}

fn parse_record(text: &str) -> DomainResult<(Frontmatter, String)> {
    let normalized = text.replace("\r\n", "\n");
    let stripped = normalized
        .strip_prefix("---\n")
        .ok_or_else(|| DomainError::Storage("record is missing opening frontmatter".to_string()))?;
    let end = stripped
        .find("\n---")
        .ok_or_else(|| DomainError::Storage("record is missing closing frontmatter".to_string()))?;
    let yaml = &stripped[..end];
    let body = &stripped[end + 4..];
    let body = body.strip_prefix('\n').unwrap_or(body);
    let frontmatter: Frontmatter = serde_yaml_ng::from_str(yaml).map_err(yaml_error)?;
    Ok((frontmatter, body.trim_end().to_string()))
}

fn write_atomic(path: &Path, content: &str) -> DomainResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| DomainError::Storage("record path has no parent".to_string()))?;
    fs::create_dir_all(parent).map_err(io_error)?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("record");
    let temporary = parent.join(format!(".{name}.tmp-{}", std::process::id()));
    fs::write(&temporary, content).map_err(io_error)?;
    fs::rename(&temporary, path).map_err(io_error)
}

fn io_error(error: std::io::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}

fn yaml_error(error: serde_yaml_ng::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}

impl DecisionStore for MarkdownStore {
    fn put(&self, decision: &Decision) -> DomainResult<()> {
        let project = self.project_dir_by_id(&decision.project_id)?;
        let path = self.decision_path(&project, decision.number);
        if let Some(existing) = self.by_number(&decision.project_id, decision.number)?
            && existing.version < decision.version
        {
            let versions = self.decision_versions_dir(&project, decision.number);
            let snapshot = versions.join(format!("v{}.md", existing.version));
            self.write_frontmatter(&snapshot, &Frontmatter::decision(&existing), "")?;
        }
        self.write_frontmatter(&path, &Frontmatter::decision(decision), "")
    }

    fn get(&self, id: &Id) -> DomainResult<Decision> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, _) in records {
            if frontmatter.kind == "decision" && frontmatter.id == id.as_str() {
                return frontmatter.into_decision();
            }
        }
        Err(DomainError::NotFound(format!("decision {id}")))
    }

    fn by_number(&self, project: &Id, number: u32) -> DomainResult<Option<Decision>> {
        let project = self.project_dir_by_id(project)?;
        let path = self.decision_path(&project, number);
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, _) = read_record(&path)?;
        if frontmatter.kind != "decision" {
            return Err(DomainError::Storage(format!(
                "expected decision record, found {}",
                frontmatter.kind
            )));
        }
        Ok(Some(frontmatter.into_decision()?))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Decision>> {
        let project = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.decisions_dir(&project))?;
        let mut decisions = records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "decision")
            .map(|(_, frontmatter, _)| frontmatter.into_decision())
            .collect::<DomainResult<Vec<_>>>()?;
        decisions.sort_by_key(|decision| decision.number);
        Ok(decisions)
    }

    fn versions(&self, project: &Id, number: u32) -> DomainResult<Vec<Decision>> {
        let project = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.decision_versions_dir(&project, number))?;
        let mut versions = records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "decision")
            .map(|(_, frontmatter, _)| frontmatter.into_decision())
            .collect::<DomainResult<Vec<_>>>()?;
        versions.sort_by_key(|version| version.version);
        Ok(versions)
    }
}

impl InterviewStore for MarkdownStore {
    fn put(&self, interview: &Interview) -> DomainResult<()> {
        let project = self.project_dir_by_id(&interview.project_id)?;
        let path = self
            .interviews_dir(&project)
            .join(format!("{}.md", interview.slug));
        self.write_frontmatter(&path, &Frontmatter::interview(interview), "")
    }

    fn get(&self, id: &Id) -> DomainResult<Interview> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, _) in records {
            if frontmatter.kind == "interview" && frontmatter.id == id.as_str() {
                return frontmatter.into_interview();
            }
        }
        Err(DomainError::NotFound(format!("interview {id}")))
    }

    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Interview>> {
        let project = self.project_dir_by_id(project)?;
        let path = self.interviews_dir(&project).join(format!("{slug}.md"));
        if !path.exists() {
            return Ok(None);
        }
        let (frontmatter, _) = read_record(&path)?;
        if frontmatter.kind != "interview" {
            return Err(DomainError::Storage(format!(
                "expected interview record, found {}",
                frontmatter.kind
            )));
        }
        Ok(Some(frontmatter.into_interview()?))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Interview>> {
        let project = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.interviews_dir(&project))?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "interview")
            .map(|(_, frontmatter, _)| frontmatter.into_interview())
            .collect()
    }
}

impl FeedbackStore for MarkdownStore {
    fn put(&self, feedback: &Feedback) -> DomainResult<()> {
        let project = self.project_dir_by_id(&feedback.project_id)?;
        let path = self
            .feedback_dir(&project)
            .join(format!("{}.md", feedback.id));
        self.write_frontmatter(&path, &Frontmatter::feedback(feedback), "")
    }

    fn get(&self, id: &Id) -> DomainResult<Feedback> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, _) in records {
            if frontmatter.kind == "feedback" && frontmatter.id == id.as_str() {
                return frontmatter.into_feedback();
            }
        }
        Err(DomainError::NotFound(format!("feedback {id}")))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Feedback>> {
        let project = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.feedback_dir(&project))?;
        records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "feedback")
            .map(|(_, frontmatter, _)| frontmatter.into_feedback())
            .collect()
    }
}

impl InterviewEventStore for MarkdownStore {
    fn put(&self, event: &InterviewEvent) -> DomainResult<()> {
        let project = self.project_dir_by_id(&event.project_id)?;
        let path = self
            .interviews_dir(&project)
            .join(event.interview_id.to_string())
            .join("events")
            .join(format!("{:04}.md", event.seq));
        self.write_frontmatter(&path, &Frontmatter::interview_event(event), "")
    }

    fn list(&self, project: &Id, interview: &Id) -> DomainResult<Vec<InterviewEvent>> {
        let project = self.project_dir_by_id(project)?;
        let directory = self
            .interviews_dir(&project)
            .join(interview.to_string())
            .join("events");
        let records = self.list_records(&directory)?;
        let mut events = records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "interview_event")
            .map(|(_, frontmatter, _)| frontmatter.into_interview_event())
            .collect::<DomainResult<Vec<_>>>()?;
        events.sort_by_key(|event| event.seq);
        Ok(events)
    }
}

impl SessionStore for MarkdownStore {
    fn put(&self, session: &Session) -> DomainResult<()> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let path = self.session_path(&project, session);
        self.write_frontmatter(&path, &Frontmatter::session(session), "")
    }

    fn get(&self, id: &Id) -> DomainResult<Session> {
        let records = self.list_records(&self.projects_root())?;
        for (_, frontmatter, _) in records {
            if frontmatter.kind == "session" && frontmatter.id == id.as_str() {
                return frontmatter.into_session();
            }
        }
        Err(DomainError::NotFound(format!("session {id}")))
    }

    fn by_source(
        &self,
        project: &Id,
        agent: &str,
        source_session_id: &str,
    ) -> DomainResult<Option<Session>> {
        let project = self.project_dir_by_id(project)?;
        for owner in [agent, CLAUDE_CODE] {
            let name = session_storage_key(owner, source_session_id);
            let path = self.sessions_dir(&project).join(format!("{name}.md"));
            if !path.exists() {
                continue;
            }
            let (frontmatter, _) = read_record(&path)?;
            if frontmatter.kind != "session" {
                continue;
            }
            let session = frontmatter.into_session()?;
            if session.agent == agent && session.source_session_id == source_session_id {
                return Ok(Some(session));
            }
        }
        Ok(None)
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Session>> {
        let project = self.project_dir_by_id(project)?;
        let records = self.list_records(&self.sessions_dir(&project))?;
        let mut sessions = records
            .into_iter()
            .filter(|(_, frontmatter, _)| frontmatter.kind == "session")
            .map(|(_, frontmatter, _)| frontmatter.into_session())
            .collect::<DomainResult<Vec<_>>>()?;
        sessions.sort_by_key(|session| std::cmp::Reverse(session.started_at));
        Ok(sessions)
    }
}

impl SessionBlobStore for MarkdownStore {
    fn put_blob(&self, session: &Session, blob_id: &str, bytes: &[u8]) -> DomainResult<()> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let name = blob_id.strip_prefix("sha256:").unwrap_or(blob_id);
        let path = project
            .join("sessions")
            .join(session_name(&project, session))
            .join("blobs")
            .join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        fs::write(&path, bytes).map_err(io_error)
    }

    fn get_blob(&self, session: &Session, blob_id: &str) -> DomainResult<Vec<u8>> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let name = blob_id.strip_prefix("sha256:").unwrap_or(blob_id);
        let path = project
            .join("sessions")
            .join(session_name(&project, session))
            .join("blobs")
            .join(name);
        fs::read(&path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                DomainError::NotFound(format!("blob {blob_id}"))
            } else {
                io_error(error)
            }
        })
    }

    fn retain_blobs(&self, session: &Session, blob_ids: &[&str]) -> DomainResult<()> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let path = project
            .join("sessions")
            .join(session_name(&project, session))
            .join("blobs");
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(io_error(error)),
        };
        if blob_ids.is_empty() {
            return fs::remove_dir_all(&path).map_err(io_error);
        }
        let kept: std::collections::HashSet<&str> = blob_ids
            .iter()
            .map(|id| id.strip_prefix("sha256:").unwrap_or(id))
            .collect();
        for entry in entries {
            let entry = entry.map_err(io_error)?;
            if !entry
                .file_name()
                .to_str()
                .is_some_and(|name| kept.contains(name))
            {
                fs::remove_file(entry.path()).map_err(io_error)?;
            }
        }
        Ok(())
    }
}

impl SessionEventStore for MarkdownStore {
    fn replace(&self, session: &Session, events: &[SessionEvent]) -> DomainResult<()> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let path = session_events_path(&project, session);
        let text = events
            .iter()
            .map(SessionEventFile::from)
            .map(|event| serde_json::to_string(&event).map_err(json_error))
            .collect::<DomainResult<Vec<_>>>()?
            .join("\n");
        let text = if text.is_empty() {
            text
        } else {
            format!("{text}\n")
        };
        write_atomic(&path, &text)
    }

    fn append(&self, session: &Session, events: &[SessionEvent]) -> DomainResult<()> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let path = session_events_path(&project, session);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(io_error)?;
        for event in events {
            let row = serde_json::to_string(&SessionEventFile::from(event)).map_err(json_error)?;
            writeln!(file, "{row}").map_err(io_error)?;
        }
        Ok(())
    }

    fn list(&self, session: &Session) -> DomainResult<Vec<SessionEvent>> {
        let project = self.project_dir_by_id(&session.project_id)?;
        let path = session_events_path(&project, session);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(io_error)?;
        let mut events = Vec::new();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let row: SessionEventFile = serde_json::from_str(line).map_err(json_error)?;
            events.push(row.into_event()?);
        }
        Ok(events)
    }
}

#[derive(Serialize, Deserialize)]
struct SessionEventFile {
    seq: u32,
    kind: String,
    actor: String,
    at: chrono::DateTime<chrono::Utc>,
    payload: String,
    source_key: String,
    block_index: u32,
    parent_uuid: Option<String>,
    sidechain: bool,
    source_type: String,
    raw_hash: String,
}

impl From<&SessionEvent> for SessionEventFile {
    fn from(event: &SessionEvent) -> Self {
        Self {
            seq: event.seq,
            kind: event.kind.as_str().to_string(),
            actor: event.actor.as_str().to_string(),
            at: event.at,
            payload: event.payload.clone(),
            source_key: event.source_key.clone(),
            block_index: event.block_index,
            parent_uuid: event.parent_uuid.clone(),
            sidechain: event.sidechain,
            source_type: event.source_type.clone(),
            raw_hash: event.raw_hash.clone(),
        }
    }
}

impl SessionEventFile {
    fn into_event(self) -> DomainResult<SessionEvent> {
        SessionEvent::create(
            self.seq,
            SessionEventKind::parse(&self.kind)?,
            SessionActor::parse(&self.actor)?,
            self.at,
            self.payload,
            self.source_key,
            self.block_index,
            self.parent_uuid,
            self.sidechain,
            self.source_type,
            self.raw_hash,
        )
    }
}

fn session_name(project: &Path, session: &Session) -> String {
    let bare = session_storage_key(CLAUDE_CODE, &session.source_session_id);
    let stored = read_record(&project.join("sessions").join(format!("{bare}.md")));
    if stored.is_ok_and(|(frontmatter, _)| frontmatter.id == session.id.as_str()) {
        bare
    } else {
        session.storage_key()
    }
}

fn session_events_path(project: &Path, session: &Session) -> PathBuf {
    project
        .join("sessions")
        .join(session_name(project, session))
        .join("events.ndjson")
}

fn json_error(error: serde_json::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}

impl TicketEventStore for MarkdownStore {
    fn append(&self, event: &TicketEvent) -> DomainResult<()> {
        let project = self.project_dir_by_id(&event.project_id)?;
        let path = project
            .join("tickets")
            .join(event.ticket_id.to_string())
            .join("events.ndjson");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        let row = serde_json::to_string(&TicketEventFile::from(event)).map_err(json_error)?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(io_error)?;
        writeln!(file, "{row}").map_err(io_error)
    }

    fn list(&self, project: &Id, ticket: &Id) -> DomainResult<Vec<TicketEvent>> {
        let project = self.project_dir_by_id(project)?;
        let path = project
            .join("tickets")
            .join(ticket.to_string())
            .join("events.ndjson");
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(path).map_err(io_error)?;
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let row: TicketEventFile = serde_json::from_str(line).map_err(json_error)?;
                row.into_event()
            })
            .collect()
    }

    fn remove(&self, project: &Id, ticket: &Id) -> DomainResult<()> {
        let folder = self
            .project_dir_by_id(project)?
            .join("tickets")
            .join(ticket.to_string());
        remove_record(&folder.join("events.ndjson"))?;
        match fs::remove_dir(&folder) {
            Err(error)
                if !matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::DirectoryNotEmpty
                ) =>
            {
                Err(io_error(error))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct TicketEventFile {
    id: String,
    project: String,
    ticket: String,
    kind: String,
    from: String,
    to: String,
    actor: String,
    source: String,
    agent: String,
    at: chrono::DateTime<chrono::Utc>,
    meta: BTreeMap<String, String>,
}

impl From<&TicketEvent> for TicketEventFile {
    fn from(event: &TicketEvent) -> Self {
        Self {
            id: event.id.to_string(),
            project: event.project_id.to_string(),
            ticket: event.ticket_id.to_string(),
            kind: event.kind.as_str().to_string(),
            from: event.from.clone(),
            to: event.to.clone(),
            actor: event.actor.clone(),
            source: event.source.clone(),
            agent: event.agent.clone(),
            at: event.at,
            meta: event.meta.clone(),
        }
    }
}

impl TicketEventFile {
    fn into_event(self) -> DomainResult<TicketEvent> {
        Ok(TicketEvent::create(
            Id::parse(&self.id)?,
            Id::parse(&self.project)?,
            Id::parse(&self.ticket)?,
            TicketEventKind::parse(&self.kind)?,
            self.from,
            self.to,
            self.actor,
            self.source,
            self.agent,
            self.at,
            self.meta,
        ))
    }
}

impl RelationStore for MarkdownStore {
    fn put(&self, project: &Id, relation: &Relation) -> DomainResult<()> {
        let path = self
            .project_dir_by_id(project)?
            .join("relations")
            .join(format!("{}.json", relation.id));
        let record = serde_json::json!({
            "id": relation.id.to_string(),
            "from": relation.from.to_string(),
            "to": relation.to.to_string(),
            "kind": relation.kind.as_str(),
            "reason": relation.reason,
            "created_by": relation.created_by,
            "created_at": relation.created_at,
        });
        write_atomic(&path, &format!("{record:#}\n"))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Relation>> {
        let folder = self.project_dir_by_id(project)?.join("relations");
        if !folder.exists() {
            return Ok(Vec::new());
        }
        let mut relations = Vec::new();
        for entry in fs::read_dir(folder).map_err(io_error)? {
            let path = entry.map_err(io_error)?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(io_error)?;
            relations.push(parse_relation(&text).map_err(|error| {
                DomainError::Storage(format!("{}: {error}", path.display()))
            })?);
        }
        Ok(relations)
    }
}

fn parse_relation(text: &str) -> DomainResult<Relation> {
    let broken = |reason: String| DomainError::Storage(format!("relation record: {reason}"));
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| broken(error.to_string()))?;
    let field = |name: &str| {
        value[name]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| broken(format!("no {name}")))
    };
    Ok(Relation {
        id: Id::new(field("id")?),
        from: Id::new(field("from")?),
        to: Id::new(field("to")?),
        kind: RelationKind::parse(&field("kind")?)?,
        reason: field("reason")?,
        created_by: field("created_by")?,
        created_at: field("created_at")?
            .parse()
            .map_err(|error: chrono::ParseError| broken(error.to_string()))?,
    })
}

impl ClaimStore for MarkdownStore {
    fn put(&self, claim: &Claim) -> DomainResult<()> {
        let mut claims = read_claims(&self.root)?;
        claims.retain(|item| item.ticket_id != claim.ticket_id);
        claims.push(claim.clone());
        write_claims(&self.root, &claims)
    }

    fn get(&self, ticket: &Id) -> DomainResult<Option<Claim>> {
        Ok(read_claims(&self.root)?
            .into_iter()
            .find(|claim| &claim.ticket_id == ticket))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Claim>> {
        Ok(read_claims(&self.root)?
            .into_iter()
            .filter(|claim| &claim.project_id == project)
            .collect())
    }

    fn remove(&self, ticket: &Id) -> DomainResult<()> {
        let mut claims = read_claims(&self.root)?;
        claims.retain(|claim| &claim.ticket_id != ticket);
        write_claims(&self.root, &claims)
    }
}

#[derive(Serialize, Deserialize)]
struct ClaimFile {
    project: String,
    ticket: String,
    actor: String,
    session: String,
    until: chrono::DateTime<chrono::Utc>,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<&Claim> for ClaimFile {
    fn from(claim: &Claim) -> Self {
        Self {
            project: claim.project_id.to_string(),
            ticket: claim.ticket_id.to_string(),
            actor: claim.actor.clone(),
            session: claim.session.clone(),
            until: claim.until,
            created_at: claim.created_at,
        }
    }
}

fn read_claims(root: &Path) -> DomainResult<Vec<Claim>> {
    let path = root.join(".folio/claims.json");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(io_error)?;
    let rows: Vec<ClaimFile> = serde_json::from_str(&text).map_err(json_error)?;
    rows.into_iter()
        .map(|row| {
            Ok(Claim {
                project_id: Id::parse(&row.project)?,
                ticket_id: Id::parse(&row.ticket)?,
                actor: row.actor,
                session: row.session,
                until: row.until,
                created_at: row.created_at,
            })
        })
        .collect()
}

fn write_claims(root: &Path, claims: &[Claim]) -> DomainResult<()> {
    let rows = claims.iter().map(ClaimFile::from).collect::<Vec<_>>();
    let text = serde_json::to_string_pretty(&rows).map_err(json_error)?;
    write_atomic(&root.join(".folio/claims.json"), &text)
}
