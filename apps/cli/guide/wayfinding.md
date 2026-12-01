# Wayfinding in folio

The wayfinder skill asks the tracker for these operations. In folio:

| Wayfinder | folio |
|---|---|
| Create the map | `folio ticket create "<title>" --wayfinder map --parent <work>` |
| Map body: Destination, Notes, Not yet specified, Out of scope | `folio ticket update <map> --body -` with the markdown on stdin |
| Decisions so far | derived: `folio ticket brief <map>` ends each answered child's row with `title: answer`; keep no such section in the body |
| Create a ticket | `folio ticket create "<title>" --parent <map> --wayfinder <type> --body -` with `## Question` on stdin |
| Wire blocking (second pass) | `folio ticket update <id> --depends-on <ids>` |
| Frontier | `folio ticket frontier <map>` |
| Claim | `folio ticket update <id> --assignee me` |
| Resolve | `folio ticket resolve <id> "<one-line answer>" --detail -` with the reasoning on stdin |
| Rule out of scope | `folio ticket resolve <id> "<why>" --cancel` |
| Link an asset or research branch | `folio worklog write "<pointer>" --ticket <id>` |
| Resolve a grilling ticket | `folio interview finish <id> "<one-line answer>" --doc -`, after the interview in `folio skills get --reference interviews` |

A decision closes only with an answer, so `ticket resolve` is its close,
cancelled included. The answer is the gist the map lists. `--detail` becomes a
resolution entry linked from the ticket, found by `folio search --kind decision`.
