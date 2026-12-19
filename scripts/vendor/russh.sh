#!/usr/bin/env bash
# The vendored russh in third_party/russh = the crates.io tarball named in russh.env + third_party/russh/MyTerm.patch
# + three files of ours (LICENSE.txt from the upstream commit, MyTerm_PATCH.md, MyTerm.patch). See
# third_party/russh/MyTerm_PATCH.md.
#
#   scripts/vendor/russh.sh check            CI: rebuild the copy from the tarball + patch and fail on any drift
#   scripts/vendor/russh.sh diff             regenerate MyTerm.patch from the edited copy (after changing the patch)
#   scripts/vendor/russh.sh update V SHA256  re-vendor russh V: download, verify, re-apply the patch (fails loudly on
#                                            any conflict, leaving the tree untouched), then update russh.env
#
# Needs: curl, tar, git, shasum or sha256sum. Writes only below a temporary directory until it has succeeded.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
dest="$root/third_party/russh"
# shellcheck source=russh.env
source "$root/scripts/vendor/russh.env"
ours=(LICENSE.txt MyTerm_PATCH.md MyTerm.patch)

die() { echo "russh.sh: $*" >&2; exit 1; }
sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# fetch VERSION SHA256 → $work/a (the pristine crate, as published)
fetch() {
  local v="$1" want="$2" crate="$work/russh-$1.crate"
  curl -sSfL --retry 3 -o "$crate" "https://static.crates.io/crates/russh/russh-$v.crate"
  local got
  got="$(sha256 "$crate")"
  [ "$got" = "$want" ] || die "russh-$v.crate: SHA-256 $got, expected $want"
  mkdir -p "$work/x"
  tar -xzf "$crate" -C "$work/x"
  mv "$work/x/russh-$v" "$work/a"
}

# fetch_license COMMIT SHA256 → $work/LICENSE.txt
fetch_license() {
  curl -sSfL --retry 3 -o "$work/LICENSE.txt" "https://raw.githubusercontent.com/Eugeny/russh/$1/LICENSE.txt"
  local got
  got="$(sha256 "$work/LICENSE.txt")"
  [ "$got" = "$2" ] || die "upstream LICENSE.txt: SHA-256 $got, expected $2"
}

# Copies the vendored tree without our own files to $work/b.
ours_stripped() {
  mkdir -p "$work/b"
  (cd "$dest" && tar -cf - --exclude ./LICENSE.txt --exclude ./MyTerm_PATCH.md --exclude ./MyTerm.patch .) |
    (cd "$work/b" && tar -xf -)
}

apply_patch() { # DIR
  [ -s "$dest/MyTerm.patch" ] || return 0
  git -C "$1" apply --check -p1 "$dest/MyTerm.patch" ||
    die "MyTerm.patch does not apply cleanly; resolve by hand (see MyTerm_PATCH.md 'Re-vendoring')"
  git -C "$1" apply -p1 "$dest/MyTerm.patch"
}

case "${1:-}" in
  check)
    fetch "$RUSSH_VERSION" "$RUSSH_CRATE_SHA256"
    fetch_license "$RUSSH_UPSTREAM_COMMIT" "$RUSSH_LICENSE_SHA256"
    for f in "${ours[@]}"; do [ -f "$dest/$f" ] || die "third_party/russh/$f is missing"; done
    cmp -s "$work/LICENSE.txt" "$dest/LICENSE.txt" || die "third_party/russh/LICENSE.txt differs from upstream"
    apply_patch "$work/a"
    ours_stripped
    if ! diff -r "$work/a" "$work/b" >"$work/drift.txt"; then
      cat "$work/drift.txt" >&2
      die "third_party/russh differs from russh-$RUSSH_VERSION.crate + MyTerm.patch (above)"
    fi
    grep -q "^version = \"$RUSSH_VERSION\"" "$dest/Cargo.toml" || die "Cargo.toml version is not $RUSSH_VERSION"
    echo "third_party/russh = russh-$RUSSH_VERSION.crate ($RUSSH_CRATE_SHA256) + MyTerm.patch: OK"
    ;;
  diff)
    fetch "$RUSSH_VERSION" "$RUSSH_CRATE_SHA256"
    ours_stripped
    # --no-prefix with directories named a and b gives a/… b/… paths (git apply -p1).
    (cd "$work" && git diff --no-index --no-prefix --no-color a b >"$work/p.patch") || true
    mv "$work/p.patch" "$dest/MyTerm.patch"
    echo "wrote third_party/russh/MyTerm.patch ($(grep -c '^diff --git' "$dest/MyTerm.patch") files)"
    ;;
  update)
    [ $# -eq 3 ] || die "usage: $0 update VERSION SHA256"
    v="$2"
    fetch "$v" "$3"
    commit="$(sed -n 's/.*"sha1": *"\([0-9a-f]*\)".*/\1/p' "$work/a/.cargo_vcs_info.json")"
    [ -n "$commit" ] || die "russh-$v.crate has no upstream commit in .cargo_vcs_info.json"
    curl -sSfL --retry 3 -o "$work/LICENSE.txt" "https://raw.githubusercontent.com/Eugeny/russh/$commit/LICENSE.txt"
    lic="$(sha256 "$work/LICENSE.txt")"
    cp -R "$work/a" "$work/new"
    apply_patch "$work/new"
    for f in "${ours[@]}"; do [ -f "$dest/$f" ] && cp "$dest/$f" "$work/new/$f"; done
    cp "$work/LICENSE.txt" "$work/new/LICENSE.txt"
    rm -rf "$dest"
    mv "$work/new" "$dest"
    sed -i.bak -e "s/^RUSSH_VERSION=.*/RUSSH_VERSION=$v/" -e "s/^RUSSH_CRATE_SHA256=.*/RUSSH_CRATE_SHA256=$3/" \
      -e "s/^RUSSH_UPSTREAM_COMMIT=.*/RUSSH_UPSTREAM_COMMIT=$commit/" -e "s/^RUSSH_LICENSE_SHA256=.*/RUSSH_LICENSE_SHA256=$lic/" \
      "$root/scripts/vendor/russh.env"
    rm -f "$root/scripts/vendor/russh.env.bak"
    echo "re-vendored russh $v (upstream $commit). Next: Cargo.lock (cargo update -p russh), the per-file notices,"
    echo "the ssh test suite, scripts/vendor/russh-advisories.sh, then: $0 check"
    ;;
  *)
    sed -n '2,12p' "$0"
    exit 2
    ;;
esac
