use chrono::{DateTime, Utc};
use folio_domain::{
    Decision, DomainError, DomainResult, Entry, EntryKind, Interview, InterviewAction,
    InterviewAnswer, InterviewEvent, InterviewPatch, InterviewStatus, InterviewTerm,
    QuestionStatus, Slug, Ticket, Wayfinder,
};

use crate::decisions::interview_decision;
use crate::tickets::Closing;
use crate::{EntryOrigin, Folio, InterviewFilter, NewAnswer, NewEntry, NewInterview, NewQuestion};

#[derive(Clone, Debug)]
pub struct PendingInterview {
    pub handled: u32,
    pub events: Vec<InterviewEvent>,
}

#[derive(Clone, Debug)]
pub struct FinishedInterview {
    pub interview: Interview,
    pub ticket: Ticket,
    pub resolved: bool,
    pub doc: Option<Entry>,
    pub decisions: Vec<Decision>,
}

impl Folio {
    pub fn create_interview(
        &self,
        project_ref: &str,
        input: NewInterview,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let base = Slug::from_title(&input.topic)?;
        let slug = self.unique_interview_slug(&project, base)?;
        let issue_id = match input.issue.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let now = self.clock.now();
        let mut interview = Interview::create(
            self.ids.next(),
            project.id,
            slug,
            input.topic,
            issue_id,
            input.created_by,
            now,
        )?;
        interview.terms = input.terms;
        let action = InterviewAction::create(&interview.topic);
        self.save_interview(interview, vec![action])
    }

    pub fn list_interviews(
        &self,
        project_ref: &str,
        filter: &InterviewFilter,
    ) -> DomainResult<Vec<Interview>> {
        let project = self.project(project_ref)?;
        let mut interviews = self.interviews.list(&project.id)?;
        interviews.retain(|interview| filter.archived.keeps(&interview.audit));
        if let Some(status) = filter.status {
            interviews.retain(|interview| interview.status == status);
        }
        interviews.sort_by_key(|interview| std::cmp::Reverse(interview.updated_at));
        Ok(interviews)
    }

    pub fn set_interview_archived(
        &self,
        project_ref: &str,
        interview_ref: &str,
        archived: bool,
    ) -> DomainResult<Interview> {
        let mut interview = self.get_interview(project_ref, interview_ref)?;
        crate::set_archived(&mut interview, archived, &self.actor, self.clock.now())?;
        self.save_interview(interview, Vec::new())
    }

    pub fn get_interview(&self, project_ref: &str, interview_ref: &str) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        self.interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))
    }

    fn save_interview(
        &self,
        mut interview: Interview,
        actions: Vec<InterviewAction>,
    ) -> DomainResult<Interview> {
        self.interviews.put(self.stamped(&mut interview))?;
        if !actions.is_empty() {
            self.record_interview_event(&interview, actions)?;
        }
        Ok(interview)
    }

    fn change_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
        change: impl FnOnce(&mut Interview, DateTime<Utc>) -> DomainResult<InterviewAction>,
    ) -> DomainResult<Interview> {
        let mut interview = self.get_interview(project_ref, interview_ref)?;
        let action = change(&mut interview, self.clock.now())?;
        self.save_interview(interview, vec![action])
    }

    pub fn add_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        input: NewQuestion,
    ) -> DomainResult<Interview> {
        self.change_interview(project_ref, interview_ref, |interview, now| {
            let question = interview.add_question(
                input.title,
                input.body,
                input.options,
                input.deps,
                input.round,
                now,
            )?;
            Ok(InterviewAction::question(&question.id, &question.title))
        })
    }

    pub fn add_interview_term(
        &self,
        project_ref: &str,
        interview_ref: &str,
        term: InterviewTerm,
    ) -> DomainResult<Interview> {
        self.change_interview(project_ref, interview_ref, |interview, now| {
            let action = InterviewAction::term(&term.term, &term.definition);
            interview.add_term(term, now)?;
            Ok(action)
        })
    }

    pub fn recommend_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        option: String,
        why: String,
    ) -> DomainResult<Interview> {
        self.change_interview(project_ref, interview_ref, |interview, now| {
            let action = InterviewAction::recommend(question_id, &option, &why);
            interview.recommend(question_id, option, why, now)?;
            Ok(action)
        })
    }

    pub fn add_interview_message(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        role: String,
        body: String,
    ) -> DomainResult<Interview> {
        self.change_interview(project_ref, interview_ref, |interview, now| {
            let action = InterviewAction::message(question_id, &role, &body);
            interview.add_message(question_id, role, body, now)?;
            Ok(action)
        })
    }

    pub fn answer_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        input: NewAnswer,
    ) -> DomainResult<Interview> {
        let answer = match (input.option, input.text) {
            (Some(option), None) => InterviewAnswer::option(option),
            (None, Some(text)) => InterviewAnswer::text(text)?,
            (Some(_), Some(_)) => {
                return Err(DomainError::Conflict(
                    "answer with an option or text, not both".to_string(),
                ));
            }
            (None, None) => return Err(DomainError::Required { field: "answer" }),
        };
        self.change_interview(project_ref, interview_ref, |interview, now| {
            let action = InterviewAction::answer(
                question_id,
                answer.kind.as_str(),
                answer.option.clone(),
                answer.text.clone(),
            );
            interview.answer(question_id, answer, now)?;
            Ok(action)
        })
    }

    pub fn skip_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
    ) -> DomainResult<Interview> {
        self.change_interview(project_ref, interview_ref, |interview, now| {
            interview.skip(question_id, now)?;
            Ok(InterviewAction::skip(question_id))
        })
    }

    pub fn complete_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
    ) -> DomainResult<Interview> {
        self.change_interview(project_ref, interview_ref, |interview, now| {
            interview.complete(now)?;
            Ok(InterviewAction::complete())
        })
    }

    pub fn pending_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
    ) -> DomainResult<PendingInterview> {
        let interview = self.active_interview(project_ref, interview_ref)?;
        let mut events = self
            .interview_events
            .list(&interview.project_id, &interview.id)?;
        events.retain(|event| {
            event.seq > interview.handled && event.actions.iter().any(InterviewAction::is_from_user)
        });
        events.sort_by_key(|event| event.seq);
        Ok(PendingInterview {
            handled: interview.handled,
            events,
        })
    }

    pub fn patch_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
        patch: InterviewPatch,
    ) -> DomainResult<Interview> {
        let interview = self.active_interview(project_ref, interview_ref)?;
        let last_seq = self.last_interview_seq(&interview)?;
        let (next, actions) = interview.patched(patch, last_seq, self.clock.now())?;
        self.save_interview(next, actions)
    }

    pub fn finish_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
        answer: &str,
        doc: &str,
        created_by: &str,
    ) -> DomainResult<FinishedInterview> {
        let mut interview = self.active_interview(project_ref, interview_ref)?;
        if interview.questions.is_empty() {
            return Err(DomainError::Conflict(
                "the interview has no questions yet".to_string(),
            ));
        }
        if let Some(question) = interview
            .questions
            .iter()
            .find(|question| question.status == QuestionStatus::Open)
        {
            return Err(DomainError::Conflict(format!(
                "question {} is still open; answer or skip it first",
                question.id
            )));
        }
        let ticket = interview.issue_id.clone().ok_or_else(|| {
            DomainError::Conflict("the interview has no ticket to resolve".to_string())
        })?;
        let ticket = self.get_ticket(project_ref, ticket.as_str())?;
        let resolved = ticket.wayfinder.is_some_and(Wayfinder::is_question);
        if resolved && doc.trim().is_empty() {
            return Err(DomainError::Required { field: "doc" });
        }
        let decided = self.decisions.list(&interview.project_id)?;
        let proposals = interview
            .questions
            .iter()
            .filter(|question| question.durable && question.status == QuestionStatus::Answered)
            .filter(|question| {
                !decided.iter().any(|decision| {
                    decision.interview_id.as_deref() == Some(interview.id.as_str())
                        && decision.question_id == question.id
                })
            })
            .map(|question| interview_decision(&interview, question, created_by))
            .collect::<DomainResult<Vec<_>>>()?;

        let (ticket, saved) = if resolved {
            let ticket = self.answer_ticket(
                project_ref,
                ticket.id.as_str(),
                answer,
                Some(doc),
                &Closing::Interview(&interview.slug),
            )?;
            (ticket, None)
        } else {
            let doc = self.keep_interview_answer(project_ref, &interview, &ticket, answer, doc)?;
            (ticket, doc)
        };
        let decisions = proposals
            .into_iter()
            .map(|proposal| self.create_decision(project_ref, proposal))
            .collect::<DomainResult<Vec<_>>>()?;
        interview.handled = self.last_interview_seq(&interview)?;
        interview.complete(self.clock.now())?;
        let interview =
            self.save_interview(interview, vec![InterviewAction::finish(answer.trim())])?;
        Ok(FinishedInterview {
            interview,
            ticket,
            resolved,
            doc: saved,
            decisions,
        })
    }

    fn keep_interview_answer(
        &self,
        project_ref: &str,
        interview: &Interview,
        ticket: &Ticket,
        answer: &str,
        doc: &str,
    ) -> DomainResult<Option<Entry>> {
        let body = [answer.trim(), doc.trim()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n");
        if body.is_empty() {
            return Ok(None);
        }
        self.write_entry(NewEntry {
            origin: EntryOrigin::default(),
            project: project_ref.to_string(),
            kind: EntryKind::Doc,
            ticket: Some(ticket.id.to_string()),
            plan: None,
            title: Some(interview.topic.clone()),
            slug: None,
            body,
            tags: Vec::new(),
            outcome: None,
            meta: std::collections::BTreeMap::from([(
                "interview".to_string(),
                interview.slug.to_string(),
            )]),
        })
        .map(Some)
    }

    fn active_interview(&self, project_ref: &str, interview_ref: &str) -> DomainResult<Interview> {
        let interview = self.get_interview(project_ref, interview_ref)?;
        if interview.status != InterviewStatus::Active {
            return Err(DomainError::Conflict(format!(
                "interview {} is {}",
                interview.slug,
                interview.status.as_str()
            )));
        }
        Ok(interview)
    }

    fn last_interview_seq(&self, interview: &Interview) -> DomainResult<u32> {
        Ok(self
            .interview_events
            .list(&interview.project_id, &interview.id)?
            .iter()
            .map(|event| event.seq)
            .max()
            .unwrap_or(0))
    }

    pub fn list_interview_events(
        &self,
        project_ref: &str,
        interview_ref: &str,
    ) -> DomainResult<Vec<InterviewEvent>> {
        let interview = self.get_interview(project_ref, interview_ref)?;
        let mut events = self
            .interview_events
            .list(&interview.project_id, &interview.id)?;
        events.sort_by_key(|event| event.seq);
        Ok(events)
    }

    pub fn interview_statuses(&self) -> &'static [InterviewStatus] {
        &InterviewStatus::ALL
    }

    fn record_interview_event(
        &self,
        interview: &Interview,
        actions: Vec<InterviewAction>,
    ) -> DomainResult<()> {
        let seq = self.last_interview_seq(interview)? + 1;
        let event = InterviewEvent::create(
            self.ids.next(),
            interview.project_id.clone(),
            interview.id.clone(),
            seq,
            self.clock.now(),
            actions,
        )?;
        self.interview_events.put(&event)
    }

    fn unique_interview_slug(
        &self,
        project: &folio_domain::Project,
        base: Slug,
    ) -> DomainResult<Slug> {
        let existing = self.interviews.list(&project.id)?;
        crate::resolve::unique_slug(base, "interview", |slug| {
            Ok(existing.iter().any(|interview| interview.slug == *slug))
        })
    }
}
