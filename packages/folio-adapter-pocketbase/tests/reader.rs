use folio_adapter_pocketbase::PocketBaseReader;
use folio_domain::{
    DecisionStatus, EntryKind, FeedbackKind, HandoffOutcome, InterviewStatus, PlanStatus, Priority,
    QuestionStatus, Status, Wayfinder,
};
use rusqlite::{Connection, params};

fn fixture() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("data.db");
    let connection = Connection::open(&path).unwrap();
    connection
        .execute_batch(
            "
            create table users (id text, email text, name text);
            create table journ_clients (id text, slug text, name text);
            create table journ_domains (id text, client text, slug text, name text);
            create table journ_projects (id text, slug text, name text, descr text, archived integer, created text, updated text, domain text);
            create table journ_issues (id text, project text, plan text, parent text, slug text, title text, body text, status text, priority text, size integer, assignee text, due_date text, wayfinder text, external_ref text, position integer, resolution text, resolution_entry text, archived integer, created text, updated text, created_by text, note text);
            create table journ_plans (id text, project text, issue text, title text, goal text, status text, tags text, created text, updated text, created_by text);
            create table journ_entries (id text, project text, issue text, plan text, kind text, slug text, title text, body text, branch text, pr text, external_ref text, meta text, tags text, created text, updated text, created_by text);
            create table journ_knowledge (id text, project text, slug text, title text, body text, tags text, created text, updated text, created_by text, symptom text, errors text, cause text, fix text, verification text, source text);
            create table journ_tags (id text, name text);
            create table journ_issue_tags (issue text, tag text);
            create table journ_entry_tags (entry text, tag text);
            create table journ_issue_links (\"from\" text, \"to\" text, kind text);
            create table journ_decisions (id text, project text, number integer, slug text, title text, content text, status text, version integer, issue text, interview text, question text, supersedes text, superseded_by text, decided_at text, created_by text, created text, updated text);
            create table journ_decision_versions (id text);
            create table journ_interviews (id text, project text, issue text, topic text, state text, finished_at text, created_by text, created text, updated text);
            create table journ_interview_events (id text, project text, interview text, seq integer, at text, actions text, created text, updated text);
            create table journ_feedback_docs (id text, project text, issue text, page text, host text, anchor text, author text, content text, status text, widget_id text, created text, updated text);
            create table journ_feedback_threads (id text, project text, issue text, page text, host text, anchor text, author text, status text, widget_id text, created text, updated text);
            create table journ_feedback_messages (id text, project text, thread text, author text, content text, created text);
            create table journ_feedback_corrections (id text, project text, doc text, author text, content text, status text, created text);
            create table journ_shares (id text);
            ",
        )
        .unwrap();
    connection
        .execute(
            "insert into users values (?1, ?2, ?3)",
            params!["u1", "thom@example.com", "Thom"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_clients values (?1, ?2, ?3)",
            params!["c1", "journ", "Journ"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_domains values (?1, ?2, ?3, ?4)",
            params!["d1", "c1", "web", "Web"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_projects values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                "p1",
                "web",
                "Web",
                "Client site",
                0,
                "2026-01-01T00:00:00Z",
                "2026-01-02T00:00:00Z",
                "d1"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_issues values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, 'Waiting for the review')",
            params![
                "t1",
                "p1",
                "",
                "",
                "ticket-one",
                "Ticket one",
                "Body",
                "open",
                "high",
                3,
                "u1",
                "",
                "wayfinder:map",
                "X-1",
                7,
                "",
                "",
                0,
                "2026-01-03T00:00:00Z",
                "2026-01-04T00:00:00Z",
                "u1"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_issues values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, '')",
            params![
                "t2",
                "p1",
                "",
                "t1",
                "ticket-two",
                "Ticket two",
                "",
                "done",
                "medium",
                0,
                "",
                "",
                "",
                "",
                0,
                "",
                "",
                0,
                "2026-01-03T00:00:00Z",
                "2026-01-04T00:00:00Z",
                "u1"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_issue_links values (?1, ?2, ?3)",
            params!["t1", "t2", "blocks"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_tags values (?1, ?2), (?3, ?4)",
            params!["tag1", "frontend", "tag2", "bug"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_issue_tags values (?1, ?2), (?3, ?4)",
            params!["t1", "tag1", "t1", "tag2"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_plans values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                "pl1",
                "p1",
                "t1",
                "Plan one",
                "Goal",
                "active",
                "[\"mcp\"]",
                "2026-01-05T00:00:00Z",
                "2026-01-06T00:00:00Z",
                "u1"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_entries values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                "e1",
                "p1",
                "t1",
                "",
                "doc",
                "doc-one",
                "Doc one",
                "Doc body",
                "feat/x",
                "https://example.com/pr/1",
                "X-1",
                "{}",
                "",
                "2026-01-07T00:00:00Z",
                "2026-01-08T00:00:00Z",
                "u1"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_entry_tags values (?1, ?2)",
            params!["e1", "tag1"],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_entries values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                "e2",
                "p1",
                "t1",
                "",
                "handoff",
                "",
                "",
                "Next",
                "feat/x",
                "",
                "",
                "{\"commit\":\"abc\"}",
                "",
                "2026-01-09T00:00:00Z",
                "2026-01-09T01:00:00Z",
                "u1"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_decisions values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                "d1",
                "p1",
                1,
                "use-markdown",
                "Use Markdown",
                "{\"title\":\"Use Markdown\",\"context\":\"Portability\",\"drivers\":[\"Git\"],\"options\":[{\"k\":\"md\",\"text\":\"Markdown\",\"pros\":[\"diffable\"],\"cons\":[]}],\"chosen\":\"md\",\"outcome\":\"Files\",\"why\":\"Small units\",\"positive\":[],\"negative\":[],\"links\":[]}",
                "accepted",
                1,
                "",
                "",
                "storage",
                "",
                "",
                "2026-01-12T00:00:00Z",
                "u1",
                "2026-01-12T00:00:00Z",
                "2026-01-12T01:00:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_interviews values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                "iv1",
                "p1",
                "t1",
                "Storage approach",
                "{\"terms\":[{\"term\":\"ADR\",\"def\":\"A decision record\",\"avoid\":[]}],\"questions\":[{\"id\":\"q1\",\"round\":1,\"deps\":[],\"title\":\"Where does state live?\",\"body\":\"Pick one\",\"options\":[{\"k\":\"md\",\"text\":\"Markdown\"},{\"k\":\"db\",\"text\":\"Database\"}],\"rec\":{\"option\":\"md\",\"why\":\"Portable\"},\"status\":\"answered\",\"durable\":true,\"answer\":{\"kind\":\"option\",\"option\":\"md\"},\"thread\":[]}]}",
                "2026-01-13T00:00:00Z",
                "u1",
                "2026-01-13T00:00:00Z",
                "2026-01-13T01:00:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_interview_events values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                "ev1",
                "p1",
                "iv1",
                1,
                "2026-01-13T00:30:00Z",
                "[{\"type\":\"answer\",\"q\":\"q1\",\"kind\":\"option\",\"option\":\"md\"}]",
                "2026-01-13T00:30:00Z",
                "2026-01-13T00:30:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_feedback_docs values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                "f1",
                "p1",
                "t1",
                "/",
                "localhost",
                "{\"xpath\":\"/html/body/main/p[1]\",\"offsetRatio\":{\"x\":0.1,\"y\":0.1}}",
                "u1",
                "Shorten this paragraph.",
                "open",
                "seed-d1",
                "2026-01-14T00:00:00Z",
                "2026-01-14T01:00:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_feedback_threads values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                "f2",
                "p1",
                "",
                "/pricing",
                "localhost",
                "{\"xpath\":\"/html/body/main/section[2]/a\",\"offsetRatio\":{\"x\":0.5,\"y\":0.5}}",
                "u1",
                "open",
                "seed-t1",
                "2026-01-14T00:00:00Z",
                "2026-01-14T01:00:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_feedback_messages values (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                "m1",
                "p1",
                "f2",
                "u1",
                "This link goes to a 404.",
                "2026-01-14T00:30:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_feedback_corrections values (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                "c1",
                "p1",
                "f1",
                "u1",
                "Shorter intro.",
                "open",
                "2026-01-14T00:40:00Z"
            ],
        )
        .unwrap();
    connection
        .execute(
            "insert into journ_knowledge values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                "k1",
                "p1",
                "knowledge-one",
                "Knowledge one",
                "Body",
                "[\"pocketbase\"]",
                "2026-01-10T00:00:00Z",
                "2026-01-11T00:00:00Z",
                "u1",
                "Symptom",
                "[\"error one\"]",
                "Cause",
                "Fix",
                "Verified",
                "X-1"
            ],
        )
        .unwrap();
    directory
}

#[test]
fn maps_legacy_records_to_domain() {
    let directory = fixture();
    let snapshot = PocketBaseReader::new(directory.path().join("data.db"))
        .snapshot()
        .unwrap();
    assert_eq!(snapshot.projects.len(), 1);
    assert_eq!(snapshot.tickets.len(), 2);
    assert_eq!(snapshot.plans.len(), 1);
    assert_eq!(snapshot.entries.len(), 2);
    assert_eq!(snapshot.decisions.len(), 1);
    assert_eq!(snapshot.interviews.len(), 1);
    assert_eq!(snapshot.interview_events.len(), 1);
    assert_eq!(snapshot.feedback.len(), 2);
    assert_eq!(snapshot.knowledge.len(), 1);
    assert_eq!(snapshot.skipped.get("handoff_outcome_defaulted"), Some(&1));

    let project = &snapshot.projects[0];
    assert_eq!(project.client, "Journ");
    assert_eq!(project.domain, "Web");

    let ticket = snapshot
        .tickets
        .iter()
        .find(|ticket| ticket.id.as_str() == "t1")
        .unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.priority, Priority::High);
    assert_eq!(ticket.wayfinder, Some(Wayfinder::Map));
    assert_eq!(ticket.external_ref, "X-1");
    assert_eq!(ticket.note, "Waiting for the review");
    assert_eq!(ticket.position, 7);
    assert_eq!(ticket.created_by, "thom@example.com");
    assert_eq!(ticket.tags, vec!["frontend", "bug"]);
    assert_eq!(ticket.depends_on.len(), 1);
    assert_eq!(ticket.depends_on[0].as_str(), "t2");

    let plan = &snapshot.plans[0];
    assert_eq!(plan.status, PlanStatus::Active);
    assert_eq!(plan.ticket_id.as_ref().unwrap().as_str(), "t1");
    assert_eq!(plan.tags, vec!["mcp"]);

    let doc = snapshot
        .entries
        .iter()
        .find(|entry| entry.kind == EntryKind::Doc)
        .unwrap();
    assert_eq!(doc.branch, "feat/x");
    assert_eq!(doc.pr, "https://example.com/pr/1");
    assert_eq!(doc.tags, vec!["frontend"]);

    let handoff = snapshot
        .entries
        .iter()
        .find(|entry| entry.kind == EntryKind::Handoff)
        .unwrap();
    assert_eq!(handoff.outcome(), Some(HandoffOutcome::Succeeded));
    assert_eq!(handoff.meta.get("commit").map(String::as_str), Some("abc"));

    let decision = &snapshot.decisions[0];
    assert_eq!(decision.status, DecisionStatus::Accepted);
    assert_eq!(decision.content.title, "Use Markdown");
    assert_eq!(decision.content.options[0].key, "md");
    assert_eq!(decision.content.chosen, "md");
    assert_eq!(decision.created_by, "thom@example.com");

    let interview = &snapshot.interviews[0];
    assert_eq!(interview.status, InterviewStatus::Completed);
    assert_eq!(interview.topic, "Storage approach");
    assert_eq!(interview.terms[0].term, "ADR");
    assert_eq!(interview.questions[0].status, QuestionStatus::Answered);
    assert!(interview.questions[0].durable);
    assert_eq!(
        interview.questions[0]
            .answer
            .as_ref()
            .unwrap()
            .option
            .as_deref(),
        Some("md")
    );

    let event = &snapshot.interview_events[0];
    assert_eq!(event.seq, 1);
    assert_eq!(event.actions[0].action, "answer");
    assert_eq!(event.actions[0].question_id.as_deref(), Some("q1"));
    assert_eq!(event.actions[0].option.as_deref(), Some("md"));

    let doc = snapshot
        .feedback
        .iter()
        .find(|item| item.kind == FeedbackKind::Doc)
        .unwrap();
    assert_eq!(doc.content, "Shorten this paragraph.");
    assert_eq!(doc.anchor.xpath, "/html/body/main/p[1]");
    assert_eq!(doc.anchor.x, 0.1);
    assert_eq!(doc.corrections[0].content, "Shorter intro.");

    let thread = snapshot
        .feedback
        .iter()
        .find(|item| item.kind == FeedbackKind::Thread)
        .unwrap();
    assert_eq!(thread.page, "/pricing");
    assert_eq!(thread.messages[0].content, "This link goes to a 404.");
    assert_eq!(thread.messages[0].author, "thom@example.com");

    let knowledge = &snapshot.knowledge[0];
    assert_eq!(knowledge.symptom, "Symptom");
    assert_eq!(knowledge.errors, vec!["error one"]);
    assert_eq!(knowledge.source, "X-1");
    assert_eq!(knowledge.created_by, "thom@example.com");
}
