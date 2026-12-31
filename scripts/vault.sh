#!/bin/sh
# Run through an authorized local shell. No server, Node or Python required.
set -eu
ROOT=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
if [ -z "${VAULT_DB:-}" ] && [ -z "${VAULT_GENRE:-}" ]; then
 VAULT_DB="$ROOT/examples/demo.sqlite3"
 VAULT_GENRE=genre:demo
fi
: "${VAULT_DB:?Set VAULT_DB and VAULT_GENRE together}"
: "${VAULT_GENRE:?Set VAULT_DB and VAULT_GENRE together}"
case "$VAULT_GENRE" in genre:?*) ;; *) echo "Invalid genre" >&2; exit 2;; esac
run() { exec "$ROOT/rust/vault6n" --db "$VAULT_DB" --genre "$VAULT_GENRE" "$@"; }
if [ "${1:-}" = latest ]; then
 case "$#" in
  2) run --latest -- find "$2";;
  3) run --latest --near "$3" -- find "$2";;
  4) run --latest --near "$3" --offset "$4" -- find "$2";;
  *) echo "latest TERM [NEAR [OFFSET]]" >&2; exit 2;;
 esac
fi
case "${1:-}/$#" in
 init/1) run -- init;;
 preview/4) run -- preview "$2" "$3" "$4";;
 ingest/5) [ "$5" = --confirm ] || exit 2; run -- ingest "$2" "$3" "$4";;
 find/2) run -- find "$2";;
 find/3) run --near "$3" -- find "$2";;
 find/4) run --near "$3" --offset "$4" -- find "$2";;
 read/2) run -- show "$2";;
 *) echo "Usage: sh scripts/vault.sh find|latest TERM [NEAR [OFFSET]] | read ID | init | preview ID DAY TITLE | ingest ID DAY TITLE --confirm" >&2; exit 2;;
esac
