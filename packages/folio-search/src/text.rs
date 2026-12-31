use folio_domain::{Decision, Feedback, Interview};

pub fn decision(decision: &Decision) -> String {
    let content = &decision.content;
    let mut parts = vec![
        &content.context,
        &content.chosen,
        &content.outcome,
        &content.why,
    ];
    parts.extend(&content.drivers);
    for option in &content.options {
        parts.extend([&option.key, &option.text]);
        parts.extend(&option.pros);
        parts.extend(&option.cons);
    }
    parts.extend(&content.positive);
    parts.extend(&content.negative);
    parts.extend(&content.links);
    joined(parts)
}

pub fn interview(interview: &Interview) -> String {
    let mut parts = Vec::new();
    for question in &interview.questions {
        parts.extend([&question.title, &question.body]);
        for option in &question.options {
            parts.extend([&option.key, &option.text]);
        }
        parts.extend(question.recommendation.iter().map(|item| &item.why));
        parts.extend(question.answer.iter().filter_map(|item| item.text.as_ref()));
        parts.extend(question.thread.iter().map(|message| &message.body));
    }
    for term in &interview.terms {
        parts.extend([&term.term, &term.definition]);
        parts.extend(&term.avoid);
    }
    joined(parts)
}

pub fn feedback(feedback: &Feedback) -> String {
    let mut parts = vec![&feedback.page, &feedback.author, &feedback.content];
    for message in &feedback.messages {
        parts.extend([&message.author, &message.content]);
    }
    for correction in &feedback.corrections {
        parts.extend([&correction.author, &correction.content]);
    }
    joined(parts)
}

fn joined(parts: Vec<&String>) -> String {
    parts
        .into_iter()
        .map(String::as_str)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
