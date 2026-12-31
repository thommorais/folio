# Host contract

Answer these from the host's documentation or a real run before you write an
integration. Write `not verified` for anything you did not check. Put the answers
in the `contract` object of the host's entry in `integrations.json`.

| Key | Question |
| --- | --- |
| `install_surface` | Which files or settings does the install write? |
| `local_commands` | Can the host run a local command? |
| `lifecycle_events` | Which events does folio receive? |
| `session_id` | Where is the exact session id? |
| `transcript_path` | Where is the transcript? |
| `flush_timing` | When does the host write the transcript to disk? |
| `delegated_agents` | How are delegated agents marked? |
| `user_override` | Which user-owned file changes the behavior? |

A skill or an instruction block alone does not give transcript access. Then
`thread_save` is `handoff` or `none`.

`autonomy` is `automatic` (a hook does it), `guided` (an instruction asks for it)
or `manual` (only on request). `thread_save` is `full` (captured while the session
runs), `import` (read later from the transcript), `handoff` or `none`.

`integrations.json` is the only list of hosts. `folio init --connect` finds a host
through `detect`, writes the block to `install.instructions`, and adds hooks when
`install.hooks` is true. `folio connect --skill` prints each `install.command`.
A normalized observation names the host by its `id` in `source_app`, and its
`session_id` must be the session of the transcript.
