use folio_application::input::{InterviewFilter, NewAnswer};
use folio_application::Folio;
use folio_domain::{DomainResult, Interview, InterviewStatus};

pub fn list_interviews(
    folio: &Folio,
    project: &str,
    status: Option<&str>,
) -> DomainResult<Vec<Interview>> {
    let status = status.map(InterviewStatus::parse).transpose()?;
    folio.list_interviews(project, &InterviewFilter { status })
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

#[cfg(test)]
mod tests {
    use folio_application::input::{NewInterview, NewQuestion};
    use folio_domain::{DomainError, InterviewOption, QuestionStatus};

    use super::{answer_question, complete_interview, list_interviews, show_interview, skip_question};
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
}
