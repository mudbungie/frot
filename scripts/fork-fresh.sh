#!/bin/sh
# Is the rustls fork frot ships still fresh? (identity.md §16.6, bl-c060)
#
# frot's TLS library is `frot-rustls`, a fork of rustls. A fork gets upstream's
# security fixes only when it is rebased, and an advisory filed against `rustls`
# does not match a crate of another name, so nothing else tells frot it is
# behind. This check does. It fails (exit 1) when either is true:
#
#   * an advisory names the rustls version the fork sits on (asked of OSV,
#     which carries the RustSec database) — at once;
#   * upstream has had a newer 0.23.x out for more than GRACE_DAYS days.
#
# It needs the network, so it is NOT a step of `make check`: the gate's builder
# resolves no names. It runs as `make fork-fresh` and daily in
# `.github/workflows/fork-fresh.yml`. Exit 75 means no verdict (a fetch failed
# or a reply was not in the expected form) — never a pass.
#
# usage: fork-fresh.sh                          fetch, then judge as of today
#        fork-fresh.sh base                     print the upstream version the
#                                               fork in Cargo.lock sits on
#        fork-fresh.sh judge INDEX OSV TODAY    judge saved replies, offline
#
# INDEX is the crates.io sparse index file for rustls (one JSON object per
# version, per line); OSV is api.osv.dev's answer for (rustls, base); TODAY is
# YYYY-MM-DD. The base is read off the fork's version: frot-rustls 0.23.NNSS
# sits on rustls 0.23.NN (SS counts the fork's own releases on that base).
set -eu

GRACE_DAYS=14
LINE=0.23
LOCK=${FORK_FRESH_LOCK:-Cargo.lock}
AGENT=fork-fresh-check

no_verdict() {
	echo "fork-fresh: no verdict — $1" >&2
	exit 75
}

base() {
	fork=$(awk '$0 == "name = \"frot-rustls\"" { getline; gsub(/[^0-9.]/, ""); print; exit }' "$LOCK")
	case $fork in
	"$LINE".[0-9][0-9][0-9]*) echo "$LINE.$((${fork##*.} / 100))" ;;
	*)
		echo "fork-fresh: $LOCK does not lock frot-rustls at a $LINE.NNSS version (found '$fork')" >&2
		exit 1
		;;
	esac
}

# Days since a fixed origin for a YYYY-MM-DD date (proleptic Gregorian).
days() {
	echo "$1" | awk -F- '{
		y = $1; m = $2; d = $3
		if (m < 3) { y -= 1; m += 12 }
		print 365 * y + int(y / 4) - int(y / 100) + int(y / 400) + int((153 * (m - 3) + 2) / 5) + d
	}'
}

judge() {
	index=$1 osv=$2 today=$3
	on=$(base)

	# OSV answers `{}` for a version no advisory names.
	if grep -q '"vulns"' "$osv"; then
		ids=$(grep -o '"id": *"[^"]*"' "$osv" | cut -d'"' -f4 | sort -u | tr '\n' ' ')
		echo "fork-fresh: FAIL — rustls $on, which the fork frot ships sits on, is named by: $ids" >&2
		echo "fork-fresh: rebase frot-rustls onto a fixed rustls and bump it here." >&2
		exit 1
	fi
	[ "$(tr -d ' \n' <"$osv")" = "{}" ] || no_verdict "OSV's reply is neither {} nor a list of advisories"

	# "PATCH PUBLISHED" for every unyanked release of the line, oldest first.
	releases=$(sed -n 's/.*"vers":"'"$LINE"'\.\([0-9]*\)".*"yanked":false.*"pubtime":"\([0-9-]*\)T.*/\1 \2/p' "$index" | sort -n)
	echo "$releases" | grep -q "^${on##*.} " || no_verdict "the index does not list rustls $on"

	newer=$(echo "$releases" | awk -v on="${on##*.}" '$1 > on')
	if [ -z "$newer" ]; then
		echo "fork-fresh: ok — the fork sits on rustls $on, the newest $LINE.x; no advisory names it"
		exit 0
	fi
	first=$(echo "$newer" | head -n 1)
	newest=$(echo "$newer" | tail -n 1)
	age=$(($(days "$today") - $(days "${first#* }")))
	state="the fork sits on rustls $on; rustls $LINE.${first% *} came out ${first#* }, $age days ago (newest: $LINE.${newest% *})"
	if [ "$age" -gt "$GRACE_DAYS" ]; then
		echo "fork-fresh: FAIL — $state. The limit is $GRACE_DAYS days." >&2
		echo "fork-fresh: rebase frot-rustls (its FORK.md) and bump it here." >&2
		exit 1
	fi
	echo "fork-fresh: ok — $state, inside the $GRACE_DAYS days allowed; no advisory names $on"
}

case ${1:-} in
base) base ;;
judge) judge "$2" "$3" "$4" ;;
"")
	on=$(base)
	tmp=$(mktemp -d)
	trap 'rm -rf "$tmp"' EXIT
	curl -fsS -A "$AGENT" -o "$tmp/index" https://index.crates.io/ru/st/rustls ||
		no_verdict "could not read the crates.io index"
	curl -fsS -A "$AGENT" -o "$tmp/osv" https://api.osv.dev/v1/query \
		-d '{"version":"'"$on"'","package":{"name":"rustls","ecosystem":"crates.io"}}' ||
		no_verdict "could not ask OSV"
	judge "$tmp/index" "$tmp/osv" "$(date -u +%Y-%m-%d)"
	;;
*)
	sed -n '2,/^set -eu/{/^set -eu/!s/^# \{0,1\}//p}' "$0" >&2
	exit 64
	;;
esac
