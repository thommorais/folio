#!/bin/sh
[ "${FOLIO_REVIEW_INNER:-}" = 1 ] && exit 0
cat <<'RULES'
folio-review rules:
1. Only the human runs folio-review decide. When a review is ready, give the user the command.
2. Record your own findings with folio-review submit. Pipe the JSON with --file -. Do not write it inside the repository.
3. Do not tell the user that a review is accepted unless folio-review status exits 0.
4. Before you run folio-review, load the folio-review skill.
RULES
