#!/bin/sh
command -v folio-verify >/dev/null 2>&1 || exit 0
exec folio-verify hook pre-tool-use
