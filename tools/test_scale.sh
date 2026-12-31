#!/usr/bin/env bash
# The gate that compares Refute with drat-trim on large proofs has to go red
# when nothing was compared. Stand-ins take the place of both checkers here, so
# this needs no solver and no build, only Linux. Refute's stand-in always says
# VERIFIED.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
t="$(mktemp -d)"
trap 'rm -rf "$t"' EXIT
mkdir "$t/pairs" "$t/empty" "$t/alone"
touch "$t/pairs/a.cnf" "$t/pairs/a.drat" "$t/alone/a.cnf" "$t/alone/a.drat" "$t/alone/b.cnf"

stand_in() {
    printf '#!/bin/sh\nprintf "%s"\nexit %s\n' "$2" "$3" > "$t/$1"
    chmod +x "$t/$1"
}
stand_in refute 's VERIFIED\\n' 0
stand_in agrees 'c parsing\\n\\rs VERIFIED\\n' 0
stand_in gives-up 'c MEMOUT: reallocation of clause database failed\\n' 0
stand_in refuses 's NOT VERIFIED\\n' 1
much="$(yes 'c more' | head -40000)"
stand_in talks "s NOT VERIFIED\\n$much\\n" 0
stand_in chatters "s VERIFIED\\n$much\\n" 0

failed=0
expect() {
    local want="$1" what="$2" yardstick="$3" dir="$4" got=0
    "$here/scale.sh" --refute "$t/refute" --drat-trim "$t/$yardstick" "$t/$dir" \
        > "$t/log" 2>&1 || got=$?
    if [ "$got" -ne "$want" ]; then
        echo "FAIL: $what: exit $got, not $want"
        cat "$t/log"
        failed=1
    else
        echo "ok: $what"
    fi
}
expect 0 "both verify" agrees pairs
expect 1 "drat-trim refuses" refuses pairs
expect 1 "drat-trim runs out of memory and exits 0" gives-up pairs
expect 1 "a good pair, and a formula without its proof" agrees alone
expect 1 "much text behind a refusal" talks pairs
expect 0 "much text behind the verdict" chatters pairs
expect 1 "nothing to compare" agrees empty
exit "$failed"
