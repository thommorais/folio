#!/bin/sh
[ "${FOLIO_VERIFY_INNER:-}" = 1 ] && exit 0
cat <<'RULES'
folio-verify rules:
1. To verify a change, run folio-verify. Do not run lint, type, test or security commands yourself.
2. Run folio-verify before you tell the user that a change is complete.
3. Report the results that folio-verify gives. Do not change the results.
4. A check with status not_configured did not run. Do not say that it passed.
5. Before you run folio-verify, load the folio-verify skill.
RULES
