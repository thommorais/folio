---
name: folio-connect
version: {{version}}
description: Set up folio for the AI tool you run in.
---

# Connect this tool to folio

Run only the commands below. Tell the user each file that a command changes.

1. Run `folio integrations list` and find your host.
2. Ask the user for the workspace folder and the project.
3. Run the command for your host from the code repository. Keep the quotes, and
   escape any quote, `$` or backtick inside a value:
   - Claude Code: `folio init --path "WORKSPACE" --project "PROJECT" --agent claude --hooks`
   - Codex: `folio init --path "WORKSPACE" --project "PROJECT" --agent codex`
   - Any other host: `folio init --path "WORKSPACE" --project "PROJECT"`. It
     writes no hooks, so capture depends on handoffs that you write.
4. Run `folio --root "WORKSPACE" doctor` and report what it says.
5. Run `folio skills get --reference behavior` and follow it. Outside the
   workspace folder, pass `--root "WORKSPACE"` to every data command.
