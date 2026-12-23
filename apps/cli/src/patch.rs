use anyhow::bail;
use folio_domain::{
    InterviewOption, InterviewPatch, InterviewRecommendation, InterviewTerm, QuestionPatch,
};
use serde::Deserialize;

use crate::failure::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PatchFile {
    #[serde(default)]
    terms: Vec<TermFile>,
    #[serde(default)]
    questions: Vec<QuestionFile>,
    agent: Option<AgentFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentFile {
    handled: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TermFile {
    term: String,
    #[serde(alias = "def")]
    definition: String,
    #[serde(default)]
    avoid: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestionFile {
    id: String,
    round: Option<u32>,
    deps: Option<Vec<String>>,
    title: Option<String>,
    body: Option<String>,
    options: Option<Vec<OptionFile>>,
    #[serde(alias = "rec")]
    recommendation: Option<RecommendationFile>,
    durable: Option<bool>,
    #[serde(default)]
    thread: Vec<MessageFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OptionFile {
    #[serde(alias = "k")]
    key: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecommendationFile {
    option: String,
    #[serde(default)]
    why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MessageFile {
    #[serde(alias = "who")]
    role: Option<String>,
    #[serde(alias = "text")]
    body: String,
}

pub fn parse(text: &str) -> anyhow::Result<InterviewPatch> {
    let file: PatchFile = serde_json::from_str(text)
        .map_err(|error| Failure::rejected(format!("the patch on stdin is not valid: {error}")))?;
    Ok(InterviewPatch {
        terms: file
            .terms
            .into_iter()
            .map(|term| InterviewTerm::create(term.term, term.definition, term.avoid))
            .collect::<Result<_, _>>()?,
        questions: file
            .questions
            .into_iter()
            .map(question)
            .collect::<anyhow::Result<_>>()?,
        handled: file.agent.map(|agent| agent.handled),
    })
}

fn question(file: QuestionFile) -> anyhow::Result<QuestionPatch> {
    let mut replies = Vec::new();
    for message in file.thread {
        if message.role.is_some_and(|role| role != "agent") {
            bail!(Failure::rejected(format!(
                "{}: a patch can only add messages from the agent",
                file.id
            )));
        }
        replies.push(message.body);
    }
    Ok(QuestionPatch {
        options: file
            .options
            .map(|options| {
                options
                    .into_iter()
                    .map(|option| InterviewOption::create(option.key, option.text))
                    .collect::<Result<_, _>>()
            })
            .transpose()?,
        recommendation: file.recommendation.map(|item| InterviewRecommendation {
            option: item.option,
            why: item.why,
        }),
        id: file.id,
        round: file.round,
        deps: file.deps,
        title: file.title,
        body: file.body,
        durable: file.durable,
        replies,
    })
}
