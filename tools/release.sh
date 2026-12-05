#!/bin/sh
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# The Rendezvous release kit (Standard §5.5, §24.3, §25.3). POSIX sh; run it
# inside `nix develop` so the pinned git, gzip, cargo-cyclonedx and nix are
# the ones used.
#
#   sh tools/release.sh fill [VERSION]
#       Pre-tag, from a CLEAN tree at HEAD. Makes the deterministic source
#       tarball rendezvous-V.tar.gz, the CycloneDX SBOM, and
#       doc/release/V/SHA256SUMS, then writes the version and the tarball
#       hash into packaging/{PKGBUILD,guix.scm,default.nix} (the lines
#       marked "tools/release.sh"). Commit the result (signed), tag vV
#       (signed, §6.3) on that commit, push, and upload
#       target/release-assets/V/* as the release assets.
#
#   sh tools/release.sh verify [VERSION]
#       Post-tag (CI runs it on every pushed v* tag). Re-makes the tarball
#       from the tag's tree and checks it against SHA256SUMS and against the
#       hash in each package definition, and checks that GitHub reports the
#       tag signature as verified.
#
#   sh tools/release.sh guix-crates
#       Regenerates packaging/guix-crates.scm from Cargo.lock. Run whenever
#       the lockfile changes; `verify` fails while they disagree. Needs
#       `guix` on PATH, which the dev shell does not carry; no daemon is
#       needed to import:
#           nix shell nixpkgs#guix -c sh tools/release.sh guix-crates
#
# Why the tarball can carry its own hash: packaging/ and doc/release/ are
# export-ignore (.gitattributes), the archive is taken from a TREE (no pax
# header naming the commit) with --mtime pinned to the last commit that
# touched a shipped path, and gzip runs with -n. So the archive of the
# hash-fill commit is byte-identical to the archive of its parent.

set -eu

REPO=Spacecraft-Software/Rendezvous
NAME=rendezvous

die() {
    printf '[ERROR] %s\n' "$1" >&2
    exit "${2:-1}"
}

info() {
    printf '[INFO] %s\n' "$1" >&2
}

root=$(git rev-parse --show-toplevel)
cd "$root"

crate_version() {
    git show "$1:Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1
}

# The deterministic tarball of REF's tree, written to $2.
make_tarball() {
    ref=$1
    dest=$2
    v=$3
    # The last commit that touched a shipped path: packaging/ and
    # doc/release/ never reach the archive, so a hash-fill commit leaves it
    # unchanged.
    ct=$(git log -1 --format=%ct "$ref" -- . ':(exclude)packaging' ':(exclude)doc/release')
    [ -n "$ct" ] || die "no commit touches a shipped path at $ref" 1
    # Archive to a file first: in a pipeline, a failed `git archive` (an old
    # git without --mtime, say) would still leave gzip a successful empty
    # input, and we would hash that.
    tar="$dest.tar"
    git archive --format=tar --prefix="$NAME-$v/" --mtime="@$ct" "$ref^{tree}" > "$tar" \
        || die "git archive failed at $ref (needs git >= 2.42 for --mtime; use nix develop)" 1
    [ -s "$tar" ] || die "git archive produced an empty archive at $ref" 1
    gzip -n -9 < "$tar" > "$dest"
    rm -f "$tar"
}

# "name version nix32" for every registry crate in a Cargo.lock on stdin.
locked_crates() {
    awk '
        /^\[\[package\]\]/ { name = ""; version = ""; source = ""; sum = "" }
        /^name = /     { gsub(/"/, "", $3); name = $3 }
        /^version = /  { gsub(/"/, "", $3); version = $3 }
        /^source = "registry\+/ { source = 1 }
        /^checksum = / { gsub(/"/, "", $3); sum = $3; if (source) print name, version, sum }
    ' | while read -r n ver hex; do
        printf '%s %s %s\n' "$n" "$ver" "$(nix hash convert --hash-algo sha256 --to nix32 "$hex")"
    done | sort
}

# "name version nix32" for every crate-source in a guix-crates.scm on stdin.
guix_crates() {
    tr -s ' \n' ' ' \
        | grep -o '(crate-source "[^"]*" "[^"]*" "[^"]*")' \
        | sed 's/(crate-source "\([^"]*\)" "\([^"]*\)" "\([^"]*\)")/\1 \2 \3/' \
        | sort
}

sha256_of() {
    sha256sum "$1" | cut -d ' ' -f 1
}

# Replaces the value on the line of $1 that carries the release marker.
fill_line() {
    file=$1
    pattern=$2
    replacement=$3
    tmp="$file.tmp"
    sed "/tools\/release.sh/s|$pattern|$replacement|" "$file" > "$tmp"
    mv "$tmp" "$file"
}

cmd_fill() {
    v=${1:-$(crate_version HEAD)}
    [ -n "$v" ] || die "cannot read the version from Cargo.toml" 2
    [ "$(crate_version HEAD)" = "$v" ] || die "Cargo.toml at HEAD is not version $v" 2
    [ -z "$(git status --porcelain --untracked-files=no)" ] \
        || die "the tree has uncommitted changes; fill runs from a clean HEAD" 2

    out="target/release-assets/$v"
    mkdir -p "$out" "doc/release/$v"
    tarball="$out/$NAME-$v.tar.gz"
    make_tarball HEAD "$tarball" "$v"
    hex=$(sha256_of "$tarball")
    info "tarball $tarball sha256 $hex"

    # SBOM from the same locked inputs, in the same run (§24.3).
    cargo cyclonedx --format json --override-filename "$NAME-$v.cdx" >/dev/null
    mv "$NAME-$v.cdx.json" "$out/"
    info "SBOM $out/$NAME-$v.cdx.json"

    (cd "$out" && sha256sum "$NAME-$v.tar.gz" "$NAME-$v.cdx.json") > "doc/release/$v/SHA256SUMS"
    cp "doc/release/$v/SHA256SUMS" "$out/SHA256SUMS"

    nix32=$(nix hash convert --hash-algo sha256 --to nix32 "$hex")
    sri=$(nix hash convert --hash-algo sha256 --to sri "$hex")
    fill_line packaging/PKGBUILD '^pkgver=[^ ]*' "pkgver=$v"
    fill_line packaging/PKGBUILD "sha256sums=('[^']*')" "sha256sums=('$hex')"
    fill_line packaging/guix.scm '(version "[^"]*")' "(version \"$v\")"
    fill_line packaging/guix.scm '(base32 "[^"]*")' "(base32 \"$nix32\")"
    fill_line packaging/default.nix 'version = "[^"]*";' "version = \"$v\";"
    fill_line packaging/default.nix 'hash = "[^"]*";' "hash = \"$sri\";"

    info "filled packaging/ for $v; review, commit (signed), then tag v$v (signed)"
    printf '%s\n' "$out"
}

cmd_verify() {
    v=${1:-$(crate_version HEAD)}
    tag="v$v"
    git rev-parse -q --verify "refs/tags/$tag" >/dev/null || die "no tag $tag" 3
    [ "$(crate_version "$tag")" = "$v" ] || die "Cargo.toml at $tag is not version $v" 2

    sums="doc/release/$v/SHA256SUMS"
    git show "$tag:$sums" > /dev/null 2>&1 || die "$sums is missing at $tag" 3

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    make_tarball "$tag" "$tmp/$NAME-$v.tar.gz" "$v"
    hex=$(sha256_of "$tmp/$NAME-$v.tar.gz")
    want=$(git show "$tag:$sums" | sed -n "s/^\([0-9a-f]*\)  $NAME-$v.tar.gz\$/\1/p")
    [ "$hex" = "$want" ] || die "tarball from $tag is $hex; SHA256SUMS says $want" 1
    info "tarball reproduces: $hex"

    nix32=$(nix hash convert --hash-algo sha256 --to nix32 "$hex")
    sri=$(nix hash convert --hash-algo sha256 --to sri "$hex")
    git show "$tag:packaging/PKGBUILD" | grep -q "sha256sums=('$hex')" || die "PKGBUILD hash differs" 1
    git show "$tag:packaging/PKGBUILD" | grep -q "^pkgver=$v " || die "PKGBUILD version differs" 1
    git show "$tag:packaging/guix.scm" | grep -q "(base32 \"$nix32\")" || die "guix.scm hash differs" 1
    git show "$tag:packaging/guix.scm" | grep -q "(version \"$v\")" || die "guix.scm version differs" 1
    git show "$tag:packaging/default.nix" | grep -q "hash = \"$sri\";" || die "default.nix hash differs" 1
    git show "$tag:packaging/default.nix" | grep -q "version = \"$v\";" || die "default.nix version differs" 1
    info "package definitions carry $v and the tarball hash"

    # The SBOM is listed beside the tarball, and when the assets are at hand
    # (the maintainer's pre-push run, after fill) every one matches.
    git show "$tag:$sums" | grep -q "  $NAME-$v.cdx.json\$" || die "SHA256SUMS does not list the SBOM" 1
    assets="target/release-assets/$v"
    if [ -d "$assets" ]; then
        git show "$tag:$sums" > "$tmp/SHA256SUMS"
        (cd "$assets" && sha256sum --quiet -c "$tmp/SHA256SUMS") || die "an asset in $assets differs from SHA256SUMS" 1
        info "assets in $assets match SHA256SUMS"
    fi

    # Guix vendors exactly the crates Cargo.lock pins: same names, versions
    # and checksums (Cargo's hex sha256 and Guix's nix32 hash the same file).
    git show "$tag:Cargo.lock" | locked_crates > "$tmp/locked"
    git show "$tag:packaging/guix-crates.scm" | guix_crates > "$tmp/guix"
    if ! cmp -s "$tmp/locked" "$tmp/guix"; then
        diff "$tmp/locked" "$tmp/guix" >&2 || true
        die "packaging/guix-crates.scm disagrees with Cargo.lock; run: sh tools/release.sh guix-crates" 1
    fi
    info "guix-crates.scm matches Cargo.lock ($(wc -l < "$tmp/locked") crates)"

    # The tag signature (§6.3). Before the push, `git verify-tag` is the only
    # check available. Once the tag is on GitHub, §6.3 requires it to show
    # "Verified" there, so GitHub's verdict is then mandatory even when the
    # local check passed (a key not registered as a GitHub signing key fails).
    signed=no
    if git verify-tag "$tag" > /dev/null 2>&1; then
        signed=local
        info "$tag signature verifies locally"
    fi
    if obj=$(gh api "repos/$REPO/git/ref/tags/$tag" --jq '.object.sha' 2> /dev/null); then
        kind=$(gh api "repos/$REPO/git/ref/tags/$tag" --jq '.object.type')
        [ "$kind" = "tag" ] || die "$tag is a lightweight tag; release tags are annotated and signed" 1
        verified=$(gh api "repos/$REPO/git/tags/$obj" --jq '.verification.verified')
        [ "$verified" = "true" ] || die "GitHub does not report $tag as verified" 1
        signed=github
        info "GitHub reports $tag as verified"
    fi
    [ "$signed" != no ] || die "cannot verify the signature of $tag (not on GitHub yet, and git verify-tag failed)" 1
}

cmd_guix_crates() {
    body=$(guix import crate --lockfile=Cargo.lock "$NAME")
    names=$(printf '%s\n' "$body" | sed -n 's/^(define \(rust-[^ ]*\)$/\1/p')
    {
        # REUSE-IgnoreStart
        printf '%s\n' ';;; SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>'
        printf '%s\n' ';;; SPDX-License-Identifier: GPL-3.0-or-later'
        # REUSE-IgnoreEnd
        printf '%s\n' ';;;'
        # shellcheck disable=SC2016 # literal backticks in the generated header
        printf '%s\n' ';;; GENERATED by `sh tools/release.sh guix-crates` from Cargo.lock'
        # shellcheck disable=SC2016 # literal backticks in the generated header
        printf '%s\n' ';;; (`guix import crate --lockfile=Cargo.lock rendezvous`). Do not edit:'
        printf '%s\n' ';;; the crates.io sources Guix vendors for its offline cargo build.'
        printf '\n%s\n\n' "$body"
        printf '(define rendezvous-cargo-inputs\n  (list'
        for n in $names; do
            printf '\n        %s' "$n"
        done
        printf '))\n'
    } > packaging/guix-crates.scm
    info "wrote packaging/guix-crates.scm ($(printf '%s\n' "$names" | wc -l) crates)"
}

case "${1:-}" in
    fill) shift; cmd_fill "$@" ;;
    verify) shift; cmd_verify "$@" ;;
    guix-crates) cmd_guix_crates ;;
    *) die "usage: sh tools/release.sh fill|verify|guix-crates [VERSION]" 2 ;;
esac
