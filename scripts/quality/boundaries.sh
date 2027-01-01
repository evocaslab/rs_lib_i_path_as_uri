#!/usr/bin/env bash
# The boundary of ARCHITECTURE.md: the library only converts a path, it does no I/O. Fails when src/lib.rs names a
# filesystem, network, process or environment API, or a Path method that asks the filesystem. Doc comments count too.
#
# Usage: scripts/quality/boundaries.sh   (run by `dossier check`)
set -euo pipefail

cd "$(dirname "$0")/../.."

apis='std::(\{[^}]*)?\b(fs|net|process|env|io)\b'
methods='\.(exists|try_exists|canonicalize|metadata|symlink_metadata|is_file|is_dir|is_symlink|read_dir|read_link)\('

status=0
grep -nE "${apis}|${methods}" src/lib.rs || status=$?
case "$status" in
0)
    echo "src/lib.rs does I/O (the lines above); ARCHITECTURE.md says it only converts" >&2
    exit 1
    ;;
1) echo "ok: src/lib.rs does no I/O" ;;
*) exit "$status" ;;
esac
