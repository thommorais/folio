use serde::{Deserialize, Serialize};

const REGISTRY: &str = include_str!("../../../docs/integrations/integrations.json");

#[derive(Deserialize)]
struct Registry {
    integrations: Vec<Integration>,
}

#[derive(Deserialize, Serialize)]
pub struct Integration {
    pub id: String,
    pub name: String,
    pub capabilities: Vec<String>,
    pub autonomy: Autonomy,
    pub thread_save: ThreadSave,
    pub install: Install,
    pub contract: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize, Serialize)]
pub struct Autonomy {
    pub bootstrap: Level,
    pub recall: Level,
    pub capture: Level,
    pub distill: Level,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Automatic,
    Guided,
    Manual,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ThreadSave {
    Full,
    Handoff,
    Import,
    None,
}

impl ThreadSave {
    pub fn as_str(self) -> &'static str {
        match self {
            ThreadSave::Full => "full",
            ThreadSave::Handoff => "handoff",
            ThreadSave::Import => "import",
            ThreadSave::None => "none",
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct Install {
    pub command: String,
    pub agent: String,
}

pub fn registry() -> anyhow::Result<Vec<Integration>> {
    Ok(serde_json::from_str::<Registry>(REGISTRY)?.integrations)
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::registry;

    const QUESTIONS: [&str; 8] = [
        "install_surface",
        "local_commands",
        "lifecycle_events",
        "session_id",
        "transcript_path",
        "flush_timing",
        "delegated_agents",
        "user_override",
    ];

    #[test]
    fn every_entry_answers_the_host_contract() {
        let checklist = include_str!("../../../docs/integrations/CONTRACT.md");
        for question in QUESTIONS {
            assert!(checklist.contains(&format!("`{question}`")), "{question}");
        }
        for host in registry().unwrap() {
            let answered: Vec<&str> = host.contract.keys().map(String::as_str).collect();
            let mut wanted = QUESTIONS.to_vec();
            wanted.sort_unstable();
            assert_eq!(answered, wanted, "{}", host.id);
        }
    }

    #[test]
    fn every_install_command_is_one_the_cli_accepts() {
        for host in registry().unwrap() {
            let words = host.install.command.split_whitespace();
            assert!(
                crate::cli::Cli::try_parse_from(words).is_ok(),
                "{}",
                host.install.command
            );
        }
    }
}
