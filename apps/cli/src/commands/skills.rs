use crate::cli::{IntegrationsCommand, SkillsCommand};
use crate::{integrations, output};

pub(super) fn run(command: Option<SkillsCommand>) -> anyhow::Result<()> {
    let reference = command.and_then(|SkillsCommand::Get { reference }| reference);
    if reference.as_deref() == Some("behavior") {
        print!("{}", include_str!("../../BEHAVIOR.md"));
        return Ok(());
    }
    if reference.is_some() {
        eprintln!("folio: the guide is one page, so this prints all of it");
    }
    print!("{}", include_str!("../../AGENT.md"));
    Ok(())
}

pub(super) fn connect(skill: bool) -> anyhow::Result<()> {
    if skill {
        print!("{}", integrations::skill()?);
    } else {
        println!(
            "Run `folio connect --skill` and follow the instructions to set up folio for the AI tool I am using."
        );
    }
    Ok(())
}

pub(super) fn integrations(command: IntegrationsCommand) -> anyhow::Result<()> {
    match command {
        IntegrationsCommand::List => output::integrations(&integrations::registry()?),
    }
    Ok(())
}
