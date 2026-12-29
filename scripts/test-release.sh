#!/usr/bin/env bash
# Checks scripts/release.sh's channel guard with a fake gh that records its
# calls and fails (nothing is published): a pre-release version publishes
# only with --prerelease, and --prerelease only a pre-release version. Then
# checks scripts/release-assets.sh: a Kindle and a Kobo release share one flat
# asset list with the Kindle's names unchanged, and split restores the
# package layout the update mirror serves. Last, verso-release's trusted
# comments: the Kobo's names the platform, so a Kindle manifest fails its check;
# embed-signature and verify need the first-install zip. And what makes the
# releases this fork's: gh asks its repository, and the original project's
# workflows don't run here.
#
#   scripts/test-release.sh
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
W="$(mktemp -d "${TMPDIR:-/tmp}/verso-release-test.XXXXXX")" || exit 1 # an empty $W would put the fake gh in /bin
trap 'rm -rf "$W"' EXIT
mkdir -p "$W/bin"
printf '#!/bin/sh\necho "gh $GH_REPO $*" >>"%s/gh.log"\nexit 1\n' "$W" >"$W/bin/gh"
chmod +x "$W/bin/gh"
FAILED=0

# expect NAME OUTPUT-PATTERN GH-CALLED(yes|no) ARGS...
expect() {
    local name="$1" pattern="$2" called="$3" out
    shift 3
    rm -f "$W/gh.log"
    if out="$(PATH="$W/bin:$PATH" "$ROOT/scripts/release.sh" "$@" 2>&1)"; then
        echo "FAIL $name: release.sh succeeded"; FAILED=1; return
    fi
    if ! grep -q -- "$pattern" <<<"$out"; then
        echo "FAIL $name: expected '$pattern' in: $out"; FAILED=1; return
    fi
    if [ "$called" = no ] && [ -e "$W/gh.log" ]; then
        echo "FAIL $name: gh was called: $(cat "$W/gh.log")"; FAILED=1; return
    fi
    if [ "$called" = yes ] && [ ! -e "$W/gh.log" ]; then
        echo "FAIL $name: stopped before gh: $out"; FAILED=1; return
    fi
    echo "ok   $name"
}

expect "publish refuses a pre-release" "is a pre-release version" no publish 0.3.0-beta.1
expect "publish-local refuses a pre-release" "is a pre-release version" no publish-local 0.3.0-rc.2
expect "--prerelease refuses a release" "is not a pre-release version" no publish --prerelease 0.3.0
expect "--prerelease publishes a pre-release" "gh is not logged in" yes publish --prerelease 0.3.0-beta.1
expect "publish takes a release" "gh is not logged in" yes publish-local 0.3.0
expect "tag takes no --prerelease" "usage" no tag --prerelease

ASSETS="$ROOT/scripts/release-assets.sh"
# check NAME COMMAND...: the command succeeds.
check() {
    local name="$1"
    shift
    if "$@"; then echo "ok   $name"; else echo "FAIL $name"; FAILED=1; fi
}
PATH="$W/bin:$PATH" "$ROOT/scripts/release.sh" publish 1.0.0 >/dev/null 2>&1
check "gh is asked about this fork, not the original" grep -q "^gh yurasmetanka/Verso " "$W/gh.log"
rm "$W/gh.log"
PATH="$W/bin:$PATH" "$ROOT/scripts/release-all.sh" >/dev/null 2>&1
check "and by release-all.sh" grep -q "^gh yurasmetanka/Verso " "$W/gh.log"
check "no script signs with the original's key" sh -c '! grep -l "verso-main\.key" "$1"/*.sh | grep -v "/test-release\.sh$"' - "$ROOT/scripts"
# only_original WORKFLOW: every job in it is skipped outside the original project.
only_original() {
    python3 -I - "$ROOT/.github/workflows/$1" <<'PY'
import re, sys
jobs = re.split(r"^  (?=[\w-]+:\s*(?:#.*)?$)", open(sys.argv[1]).read().split("\njobs:\n", 1)[1], flags=re.M)[1:]
sys.exit(not jobs or not all(re.search(r"^    if: github\.repository == 'ShaderCompilation/Verso'( && \([^()]*\))?$", j, re.M) for j in jobs))
PY
}
for f in updates-mirror.yml site.yml dictionaries.yml; do
    check "$f runs only for the original project" only_original "$f"
done
# tag in a copy: it must stop at the first thing that isn't this fork's, and
# before it makes a tag. Its git never reaches the network, so a broken guard
# fails here and pushes nothing.
R="$W/repo"
mkdir -p "$R/scripts" "$R/dist/release-notes" "$R/crates/verso-update/keys" "$R/crates/verso/src/update" "$W/offline"
cp "$ROOT/scripts/release.sh" "$R/scripts/"
cp "$ROOT/crates/verso-update/keys/"*.pub "$R/crates/verso-update/keys/"
cp "$ROOT/crates/verso/src/update/mod.rs" "$R/crates/verso/src/update/"
echo notes >"$R/dist/release-notes/1.0.0.txt"
printf '#!/bin/sh\necho "verso#1.0.0"\n' >"$W/offline/cargo"
printf '#!/bin/sh\ncase "$1" in push | ls-remote) exit 1 ;; esac\nexec "%s" "$@"\n' "$(command -v git)" >"$W/offline/git"
chmod +x "$W/offline/cargo" "$W/offline/git"
git init -q -b master "$R"
git -C "$R" config user.name test
git -C "$R" config user.email test@localhost
# refuses NAME PATTERN: release.sh tag, with the copy as it is now, stops with PATTERN.
refuses() {
    local out
    git -C "$R" add -A && git -C "$R" commit -q --no-gpg-sign --allow-empty -m "$1"
    out="$(PATH="$W/offline:$PATH" "$R/scripts/release.sh" tag 2>&1)"
    check "$1" sh -c 'echo "$1" | grep -q -- "$2" && [ -z "$(git -C "$3" tag)" ]' - "$out" "$2" "$R"
}
git -C "$R" remote add origin https://github.com/ShaderCompilation/Verso.git
refuses "tag refuses the original's repository" "origin is not yurasmetanka/Verso"
git -C "$R" remote set-url origin https://github.com/yurasmetanka/Verso.git
cp "$ROOT/crates/verso-update/testdata/test.pub" "$R/crates/verso-update/keys/main.pub"
refuses "tag refuses a key a merge brought" "main.pub isn't this fork's key"
rm "$R/crates/verso-update/keys/main.pub"
sed 's#^pub const RELEASES_URL.*#pub const RELEASES_URL: \&str = "https://updates.verso-reader.app/";#' \
    "$ROOT/crates/verso/src/update/mod.rs" >"$R/crates/verso/src/update/mod.rs"
refuses "tag refuses the original's address" "RELEASES_URL in .* isn't this fork's"
cp "$ROOT/crates/verso/src/update/mod.rs" "$R/crates/verso/src/update/mod.rs"
rm "$R/crates/verso-update/keys/fork.pub"
refuses "tag refuses to release without the key" "no crates/verso-update/keys/fork.pub"
check "this checkout's keys and address are the fork's" "$ROOT/scripts/release.sh" check
check "no other workflow uses the original's server or secrets" \
    sh -c '! grep -lE "secrets\.|verso-reader\.app" "$1"/*.yml | grep -vE "/(updates-mirror|site|dictionaries)\.yml$"' - "$ROOT/.github/workflows"
check "release.yml packages only for the Kindle" \
    test "$(grep -o "platforms=.*]" "$ROOT/.github/workflows/release.yml")" = 'platforms=["kindle"]'
P="$W/pkg"
mkdir -p "$P/kobo"
for f in latest.json latest.json.minisig app-0.3.0.tar.gz verso-0.3.0.zip verso-0.3.0.kpkg \
    kobo/latest.json kobo/latest.json.minisig kobo/kobo-app-0.3.0.tar.gz kobo/verso-0.3.0-kobo.zip; do
    echo "$f" >"$P/$f"
done
"$ASSETS" flat "$P" "$W/flat" >/dev/null 2>&1 || { echo "FAIL flat"; FAILED=1; }
check "flat keeps the Kindle's names and renames the Kobo manifest" \
    test "$(cd "$W/flat" && ls | tr '\n' ' ')" = "app-0.3.0.tar.gz kobo-app-0.3.0.tar.gz kobo-latest.json kobo-latest.json.minisig latest.json latest.json.minisig verso-0.3.0-kobo.zip verso-0.3.0.kpkg verso-0.3.0.zip "
check "kobo-latest.json is the Kobo's manifest" cmp -s "$W/flat/kobo-latest.json" "$P/kobo/latest.json"
"$ASSETS" split "$W/flat" >/dev/null 2>&1 || { echo "FAIL split"; FAILED=1; }
check "split restores the package layout" diff -r "$P" "$W/flat"
mkdir -p "$W/clash/kobo"
cp "$P/latest.json" "$W/clash/"
cp "$P/kobo/latest.json" "$P/kobo/kobo-app-0.3.0.tar.gz" "$W/clash/kobo/"
cp "$P/app-0.3.0.tar.gz" "$W/clash/kobo/"
check "flat refuses a Kobo file with a Kindle name" \
    sh -c '! "$1" flat "$2" "$3" 2>/dev/null' - "$ASSETS" "$W/clash" "$W/clash-flat"
check "the release text has a Kobo line with a Kobo release" \
    sh -c '"$1" body "$2" "$3" | grep -qx "Kobo (.*): verso-0.3.0-kobo.zip"' - "$ASSETS" "$P/latest.json" "$P"
rm -r "$P/kobo"
check "the release text doesn't send people to the original's downloads" \
    sh -c '! "$1" body "$2" "$3" | grep -qE "verso-reader.app/install|sponsors"' - "$ASSETS" "$P/latest.json" "$P"
check "and none without" sh -c '! "$1" body "$2" "$3" | grep -q Kobo' - "$ASSETS" "$P/latest.json" "$P"

# The test fixture: a 0.3.0 release signed for the Kindle with test.pub.
(cd "$ROOT" && cargo build --locked --quiet -p verso-update --bin verso-release) || { echo "FAIL build verso-release"; exit 1; }
TOOL="$ROOT/target/debug/verso-release"
FIX="$ROOT/crates/verso-update/testdata"
check "the Kindle's trusted comment names the version" \
    test "$("$TOOL" trusted-comment --manifest "$FIX/latest.json")" = "verso 0.3.0"
check "the Kobo's names the platform too" \
    test "$("$TOOL" trusted-comment --manifest "$FIX/latest.json" --kobo)" = "verso 0.3.0 kobo"
mkdir -p "$W/signed"
cp "$FIX"/latest.json "$FIX"/latest.json.minisig "$FIX"/*-0.3.0.tar.gz "$W/signed/"
check "and not as a Kobo release" \
    sh -c '"$1" verify --release "$2" --kobo --key "$3" 2>&1 | grep -q "verso 0.3.0 kobo"' - "$TOOL" "$W/signed" "$FIX/test.pub"
# The first-install zip carries the manifest, and embed-signature its signature;
# a Kobo release checks the trusted comment before the zip.
check "verify refuses a folder without its zip" \
    sh -c '"$1" verify --release "$2" --key "$3" 2>&1 | grep -q "verso-0.3.0.zip"' - "$TOOL" "$W/signed" "$FIX/test.pub"
python3 -I - "$W/signed/verso-0.3.0.zip" "$FIX/latest.json" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w") as z:
    z.write(sys.argv[2], "verso/update/release/0.3.0/latest.json")
PY
check "verify refuses a zip with the manifest but no signature" \
    sh -c '"$1" verify --release "$2" --key "$3" 2>&1 | grep -q "holds no signature"' - "$TOOL" "$W/signed" "$FIX/test.pub"
check "embed-signature appends the signature" \
    sh -c '"$1" embed-signature --release "$2" --key "$3" >/dev/null' - "$TOOL" "$W/signed" "$FIX/test.pub"
check "a Kindle release verifies as one" \
    sh -c '"$1" verify --release "$2" --key "$3" >/dev/null' - "$TOOL" "$W/signed" "$FIX/test.pub"
exit "$FAILED"
