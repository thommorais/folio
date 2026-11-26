#!/bin/sh
command -v folio-review >/dev/null 2>&1 || exit 0
exec folio-review hook pre-tool-use
