#!/usr/bin/env bash
# Cuts and publishes Verso releases (paired with .github/workflows/release.yml).
#
#   scripts/release.sh tag                     tag & push v<Cargo.toml version> to trigger CI
#   scripts/release.sh publish [VERSION]       download CI draft, sign locally, verify & publish
#   scripts/release.sh publish-local [VERSION] verify local target/package/<V>/ & publish directly
#   scripts/release.sh check                   the keys and the address are this fork's (release.yml)
#
# A pre-release version (0.3.0-beta.1) publishes only with --prerelease after
# publish or publish-local: a GitHub pre-release, not "latest", where Verso
# looks for updates. Without the flag it is refused, so a beta can't become
# the device's update by accident.
#
# Everything goes to this fork's GitHub Releases (REPO), the only place its
# Verso looks. Kindle only: a release with a kobo/ folder is refused.
#
# Signing always stays local via scripts/sign-release.sh (~/.minisign/).
# The steps are in docs/releasing.md.
set -euo pipefail
cd "$(dirname "$0")/.."

# gh's own choice in a fork's clone can be the original project.
REPO=yurasmetanka/Verso
export GH_REPO="$REPO"

die() { echo "release.sh: $*" >&2; exit 1; }
crate_version() { cargo pkgid -p verso | sed 's/.*[#@]//'; }
# check_channel VERSION PRERELEASE(0|1): a version with a "-" is a pre-release,
# and only the explicit --prerelease path may publish one (and only one).
# Sets CHANNEL, the gh release flags for it.
check_channel() {
    case "$1" in
    *-*) [ "$2" = 1 ] || die "$1 is a pre-release version; publish it with --prerelease (not as the latest release)" ;;
    *) [ "$2" = 0 ] || die "$1 is not a pre-release version; publish it without --prerelease" ;;
    esac
    if [ "$2" = 1 ]; then CHANNEL=(--prerelease --latest=false); else CHANNEL=(--prerelease=false --latest); fi
}
need_gh() {
    command -v gh >/dev/null 2>&1 || die "gh CLI is required (https://cli.github.com/)"
    gh auth status >/dev/null 2>&1 || die "gh is not logged in; run 'gh auth login'"
}
# Tags and master are pushed to origin.
need_origin() {
    case "$(git remote get-url --push origin)" in
    *github.com[:/]"$REPO" | *github.com[:/]"$REPO".git) ;;
    *) die "origin is not $REPO" ;;
    esac
}

# What a merge of the original project could bring back: its release keys and
# its address. The tests check this too, but they don't run on every computer
# that can tag.
check_ours() {
    local key
    [ -s crates/verso-update/keys/fork.pub ] || die "no crates/verso-update/keys/fork.pub: such a Verso could never verify an update"
    for key in crates/verso-update/keys/*.pub; do
        case "${key##*/}" in
        fork.pub | catalog.pub) ;;
        *) die "$key isn't this fork's key; remove it" ;;
        esac
    done
    grep -q "^pub const RELEASES_URL: &str = \"https://github.com/$REPO/releases/latest/download/\";" \
        crates/verso/src/update/mod.rs || die "RELEASES_URL in crates/verso/src/update/mod.rs isn't this fork's"
}

cmd_tag() {
    local version tag branch
    version="$(crate_version)"
    tag="v$version"
    branch="$(git rev-parse --abbrev-ref HEAD)"
    need_origin
    [ "$branch" = "master" ] || die "switch to 'master' before tagging (on '$branch')"
    [ -z "$(git status --porcelain --ignore-submodules=none)" ] || die "uncommitted changes; commit first"
    [ -s "dist/release-notes/$version.txt" ] || die "write dist/release-notes/$version.txt first"
    check_ours
    git rev-parse -q --verify "refs/tags/$tag" >/dev/null && die "tag $tag already exists locally"
    git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null 2>&1 && die "tag $tag already exists on origin"
    git tag -a "$tag" -m "Verso $version"
    git push origin master
    git push origin "$tag"
    echo "==> pushed $tag; GitHub Actions is building the draft release"
    echo "    watch:   gh run watch --repo $REPO"
    echo "    publish: scripts/release.sh publish $version"
}

cmd_publish() {
    local pre="$1" version tag out draft
    version="${2:-$(crate_version)}" # not in the local line: that would hide a cargo failure
    check_channel "$version" "$pre"
    need_gh
    tag="v$version"
    out="target/package/$version"
    draft="$(gh release view "$tag" --json isDraft -q .isDraft 2>/dev/null || true)"
    [ -n "$draft" ] || die "no GitHub release found for $tag yet (check: gh run list --repo $REPO --workflow=release.yml)"
    [ "$draft" = "true" ] || die "release $tag is already published"
    echo "==> downloading draft release $tag into $out"
    rm -rf "$out" && mkdir -p "$out"
    gh release download "$tag" --dir "$out"
    scripts/release-assets.sh split "$out"
    [ -f "$out/latest.json" ] || die "downloaded draft has no latest.json"
    [ ! -d "$out/kobo" ] || die "the draft has Kobo files; this fork releases for the Kindle only"
    echo "==> signing and verifying $version"
    scripts/sign-release.sh "$version"
    echo "==> uploading the signature and the zip that now carries it, and publishing $tag"
    # The signature first, then the zip (sign-release.sh appended the
    # signature to it). With the signature up, a failed zip upload leaves a
    # draft whose zip lacks the embed, so the retry's sign-release.sh re-signs
    # and embeds cleanly: signatures never have to repeat byte for byte. (A
    # zip upload that fails after --clobber removed the old asset leaves the
    # draft without the zip, and a signature upload that fails after it
    # removed the old one, over a zip that already holds an embed, leaves a
    # zip without its signature: re-run the release workflow.)
    gh release upload "$tag" "$out/latest.json.minisig" --clobber
    gh release upload "$tag" "$out/verso-$version.zip" --clobber
    gh release edit "$tag" --draft=false "${CHANNEL[@]}"
    echo "==> published $tag: $(gh release view "$tag" --json url -q .url)"
}

cmd_publish_local() {
    local pre="$1" version tag out notes
    version="${2:-$(crate_version)}"
    check_channel "$version" "$pre"
    need_gh
    tag="v$version"
    out="target/package/$version"
    notes="dist/release-notes/$version.txt"
    [ -f "$out/latest.json" ] || die "no $out/latest.json; run scripts/package.sh first"
    [ ! -d "$out/kobo" ] || die "$out has a Kobo release; this fork releases for the Kindle only"
    need_origin
    check_ours
    [ -s "$notes" ] || die "missing release notes: $notes"
    gh release view "$tag" >/dev/null 2>&1 && die "GitHub release $tag already exists"
    if [ ! -f "$out/latest.json.minisig" ]; then
        scripts/sign-release.sh "$version"
    else
        cargo build --release --locked --quiet -p verso-update --bin verso-release
        target/release/verso-release embed-signature --release "$out"
        target/release/verso-release verify --release "$out"
    fi
    local assets; assets="$(mktemp -d)"
    scripts/release-assets.sh flat "$out" "$assets"
    git rev-parse -q --verify "refs/tags/$tag" >/dev/null || git tag -a "$tag" -m "Verso $version"
    git push origin master
    echo "==> creating and publishing $tag from $out"
    # The GitHub page also has the optional <version>.github.md, how to
    # install and a line about the original; the notes file is shown on the
    # device.
    local body; body="$(mktemp)"
    scripts/release-assets.sh body "$notes" "$out" > "$body"
    gh release create "$tag" "$assets"/* \
        --target "$(git rev-parse "$tag^{commit}")" \
        --title "Verso $version" \
        --notes-file "$body" \
        "${CHANNEL[@]}"
    rm -rf "$body" "$assets"
    git fetch origin tag "$tag" >/dev/null 2>&1 || true
    echo "==> published $tag: $(gh release view "$tag" --json url -q .url)"
}

cmd="${1:-}"
[ $# -eq 0 ] || shift
pre=0
if [ "${1:-}" = "--prerelease" ]; then pre=1; shift; fi
case "$cmd" in
tag) [ $# -eq 0 ] && [ "$pre" = 0 ] || die "usage: $0 tag"; cmd_tag ;;
check) [ $# -eq 0 ] && [ "$pre" = 0 ] || die "usage: $0 check"; check_ours ;;
publish) [ $# -le 1 ] || die "usage: $0 publish [--prerelease] [VERSION]"; cmd_publish "$pre" "${1:-}" ;;
publish-local) [ $# -le 1 ] || die "usage: $0 publish-local [--prerelease] [VERSION]"; cmd_publish_local "$pre" "${1:-}" ;;
*) echo "usage: $0 tag | check | publish [--prerelease] [VERSION] | publish-local [--prerelease] [VERSION]" >&2; exit 2 ;;
esac
