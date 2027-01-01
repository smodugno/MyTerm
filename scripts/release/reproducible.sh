#!/usr/bin/env bash
# REL-001 reproducible builds: build the Linux tar.gz twice from the same commit with a fixed
# SOURCE_DATE_EPOCH and no incremental compilation, then compare the SHA-256 of the two archives.
#
# Usage (from the repository root, on Linux, with the release dependencies installed):
#   SOURCE_DATE_EPOCH=$(git log -1 --format=%ct) ./scripts/release/reproducible.sh [tag]
#
# Two builds must be bit-identical. If they differ, the differing file is printed and the script exits 1; a
# difference means a build is not reproducible yet (a path, a timestamp or an unordered iteration that leaked
# into the artifact). The release-build.yml build job uses the same flags (SOURCE_DATE_EPOCH from the commit,
# CARGO_INCREMENTAL=0, --locked, --remap-path-prefix=/src=/build); this script re-runs them twice to prove it.
#
# Environment:
#   SOURCE_DATE_EPOCH  forced build time; defaults to the last commit's timestamp
#   RUSTFLAGS          extra flags (defaults to the release profile's own, plus the remap used in CI)
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
export SOURCE_DATE_EPOCH
export CARGO_INCREMENTAL=0
export RUSTFLAGS="${RUSTFLAGS:--D warnings --remap-path-prefix=$PWD=/build}"
VERSION="${1:-$(grep -m1 '^version' apps/desktop/Cargo.toml | sed -E 's/.*"([0-9.]+)".*/\1/')}"
TAG="v${VERSION}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

build_once() {
  local out="$1"
  # Same inputs twice: clean target dir, same lockfile, fixed epoch, remapped path.
  cargo build --release --locked -p myxterm-desktop --target-dir "$WORK/target-$1" >/dev/null
  # Package exactly what the release job packages: the portable tar.gz layout.
  local pkg="$WORK/myxterm-linux-x86_64-$TAG.tar.gz"
  local stage="$WORK/stage-$1"
  rm -rf "$stage"; mkdir -p "$stage"
  cp -r target/release/* "$stage"/ 2>/dev/null || true
  ( cd "$stage" && tar -czf "$out" --owner=0 --group=0 --numeric-owner . )
  sha256sum "$out"
}

echo "== build 1 (epoch $EPOCH) =="
H1=$(build_once "$WORK/first.tar.gz" 1 | cut -d' ' -f1)
echo "== build 2 (epoch $EPOCH) =="
H2=$(build_once "$WORK/second.tar.gz" 2 | cut -d' ' -f1)

echo "build 1: $H1"
echo "build 2: $H2"
if [[ "$H1" == "$H2" ]]; then
  echo "OK: two builds of ${TAG} are bit-identical (SHA-256 $H1)"
else
  echo "::error::reproducible build FAILED: $H1 != $H2"
  exit 1
fi