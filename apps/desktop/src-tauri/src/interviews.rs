use folio_application::input::{InterviewFilter, NewAnswer};
use folio_application::{FinishedInterview, Folio};
use folio_domain::{DomainResult, Interview, InterviewStatus};

pub fn list_interviews(
    folio: &Folio,
    project: &str,
    status: Option<&str>,
) -> DomainResult<Vec<Interview>> {
    let status = status.map(InterviewStatus::parse).transpose()?;
    folio.list_interviews(project, &InterviewFilter { status, ..Default::default() })
}

pub fn show_interview(folio: &Folio, project: &str, interview: &str) -> DomainResult<Interview> {
    folio.get_interview(project, interview)
}

pub fn answer_question(
    folio: &Folio,
    project: &str,
    interview: &str,
    question: &str,
    option: Option<String>,
    text: Option<String>,
) -> DomainResult<Interview> {
    folio.answer_question(
        project,
        interview,
        question,
        NewAnswer {
            option,
            text,
        },
    )
}

pub fn skip_question(
    folio: &Folio,
    project: &str,
    interview: &str,
    question: &str,
) -> DomainResult<Interview> {
    folio.skip_question(project, interview, question)
}

pub fn complete_interview(
    folio: &Folio,
    project: &str,
    interview: &str,
) -> DomainResult<Interview> {
    folio.complete_interview(project, interview)
}

pub fn finish_interview(
    folio: &Folio,
    project: &str,
    interview: &str,
    answer: &str,
    doc: &str,
    created_by: &str,
) -> DomainResult<FinishedInterview> {
    folio.finish_interview(project, interview, answer, doc, created_by)
}

#[cfg(test)]
mod tests {
    use folio_application::input::{NewInterview, NewQuestion, NewTicket};
    use folio_domain::{
        DomainError, InterviewOption, InterviewPatch, QuestionPatch, QuestionStatus,
    };

    use super::{
        answer_question, complete_interview, finish_interview, list_interviews, show_interview,
        skip_question,
    };
    use crate::state;

    struct Workspace {
        _folder: tempfile::TempDir,
        folio: folio_application::Folio,
    }

    fn workspace() -> Workspace {
        let folder = tempfile::tempdir().unwrap();
        let folio = state::build(folder.path().to_path_buf());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        folio
            .create_interview(
                "acme",
                NewInterview {
                    topic: "How dense".to_string(),
                    issue: None,
                    terms: Vec::new(),
                    created_by: "local".to_string(),
                },
            )
            .unwrap();
        folio
            .add_question(
                "acme",
                "how-dense",
                NewQuestion {
                    title: "Does it need a layout library?".to_string(),
                    body: "At 200 nodes?".to_string(),
                    options: vec![
                        InterviewOption::create("yes", "Yes").unwrap(),
                        InterviewOption::create("no", "No").unwrap(),
                    ],
                    deps: Vec::new(),
                    round: Some(1),
                },
            )
            .unwrap();
        Workspace {
            _folder: folder,
            folio,
        }
    }

    #[test]
    fn lists_and_opens_interviews() {
        let workspace = workspace();

        let interviews = list_interviews(&workspace.folio, "acme", Some("active")).unwrap();
        let interview = show_interview(&workspace.folio, "acme", "how-dense").unwrap();

        assert_eq!(interviews.len(), 1);
        assert_eq!(interview.topic, "How dense");
        assert_eq!(interview.questions.len(), 1);
    }

    #[test]
    fn answers_a_question_by_option() {
        let workspace = workspace();

        let answered = answer_question(
            &workspace.folio,
            "acme",
            "how-dense",
            "q1",
            Some("yes".to_string()),
            None,
        )
        .unwrap();

        assert_eq!(answered.questions[0].status, QuestionStatus::Answered);
        assert_eq!(
            answered.questions[0].answer.as_ref().unwrap().option.as_deref(),
            Some("yes")
        );
    }

    #[test]
    fn refuses_both_an_option_and_text() {
        let workspace = workspace();

        let result = answer_question(
            &workspace.folio,
            "acme",
            "how-dense",
            "q1",
            Some("yes".to_string()),
            Some("Yes".to_string()),
        );

        assert!(matches!(result, Err(DomainError::Conflict(_))));
    }

    #[test]
    fn skips_and_completes_an_interview() {
        let workspace = workspace();

        let skipped = skip_question(&workspace.folio, "acme", "how-dense", "q1").unwrap();
        assert_eq!(skipped.questions[0].status, QuestionStatus::Skipped);

        let completed = complete_interview(&workspace.folio, "acme", "how-dense").unwrap();
        assert_eq!(completed.status, folio_domain::InterviewStatus::Completed);
        assert!(completed.finished_at.is_some());
    }

    #[test]
    fn finishes_an_interview_with_its_decisions_and_keeps_a_work_ticket_open() {
        let workspace = workspace();
        let folio = &workspace.folio;
        folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Choose storage".to_string(),
                    ..Default::default()
                },
            )
            .unwrap();
        folio
            .create_interview(
                "acme",
                NewInterview {
                    topic: "Storage".to_string(),
                    issue: Some("choose-storage".to_string()),
                    terms: Vec::new(),
                    created_by: "local".to_string(),
                },
            )
            .unwrap();
        folio
            .patch_interview(
                "acme",
                "storage",
                InterviewPatch {
                    questions: vec![QuestionPatch {
                        id: "q1".to_string(),
                        title: Some("Which format?".to_string()),
                        durable: Some(true),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            )
            .unwrap();

        let early = finish_interview(folio, "acme", "storage", "Markdown", "# Design", "sam");
        assert!(matches!(early, Err(DomainError::Conflict(_))));

        answer_question(folio, "acme", "storage", "q1", None, Some("Markdown".to_string())).unwrap();
        let finished =
            finish_interview(folio, "acme", "storage", "Markdown", "# Design", "sam").unwrap();

        assert_eq!(finished.interview.status, folio_domain::InterviewStatus::Completed);
        assert_eq!(finished.ticket.status, folio_domain::Status::Open);
        assert_eq!(finished.decisions.len(), 1);
        let dto = crate::dto::FinishedInterviewDto::from(&finished);
        assert_eq!(dto.ticket, "choose-storage");
        assert!(!dto.resolved);
        assert_eq!(dto.decisions, 1);
        assert!(dto.interview.questions[0].durable);
    }
}
