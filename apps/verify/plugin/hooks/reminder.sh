#!/bin/sh
[ "${FOLIO_VERIFY_INNER:-}" = 1 ] && exit 0
echo 'To verify a change, run folio-verify. Do not run the lint, type, test or security commands yourself. The folio-verify skill tells you how.'
