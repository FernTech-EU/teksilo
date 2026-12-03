#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech
#
# Compare the public API of every published library crate with its last
# release on crates.io, using cargo-semver-checks. The rule it checks is in
# CONTRIBUTING.md, "Versions and releases".
#
#   tools/semver-check.sh                 between releases
#   tools/semver-check.sh --release       on a release commit
#   tools/semver-check.sh --shard 2/3     the second third of the crates
#   tools/semver-check.sh -p teksilo-core one crate (repeatable)
#
# Between releases the manifests still carry the last released version, so
# the question asked is "would this be publishable as a patch?"
# (`--release-type minor`: additions are fine, a breaking change is not).
# A breaking change is then reported and the script exits 0: it is allowed,
# and it means the next release must move the minor number.
#
# With --release the manifests carry the version about to be published, the
# tool derives the kind of bump from the two versions, and a breaking change
# under a patch bump exits 1.
#
# Exit status: 0 nothing to report, or findings outside --release;
# 1 a breaking change under --release; 2 usage or environment error.
# A crate the tool cannot analyse (its exit 101, for example a rustdoc JSON
# format newer than the installed tool) is reported as a warning and does not
# fail the run: a tool that lags a new Rust release must not block a release.
#
# Features: each crate is checked with its default features. The tool's own
# default enables every feature, which here would pull Servo and the system
# font features into the build.
#
# Opting out: a published crate that makes no stability promise (test support,
# for example) says so in its own manifest,
#
#   [package.metadata.teksilo]
#   semver-check = false
#
# and is skipped, with a note, whether listed with -p or not. The script names
# no crate: the key is the only way out.

set -uo pipefail

release=0
shard_index=1
shard_count=1
packages=()

while (( $# > 0 )); do
  case "$1" in
    --release) release=1 ;;
    --shard)
      shift
      [[ "${1:-}" =~ ^([0-9]+)/([0-9]+)$ ]] || { echo "usage: --shard I/N" >&2; exit 2; }
      shard_index=${BASH_REMATCH[1]}
      shard_count=${BASH_REMATCH[2]}
      (( shard_index >= 1 && shard_index <= shard_count )) || { echo "--shard: I must be in 1..N" >&2; exit 2; }
      ;;
    -p|--package) shift; packages+=("${1:?-p needs a crate name}") ;;
    -h|--help) sed -n '5,41p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

cd "$(dirname "$0")/.."

if ! cargo semver-checks --version >/dev/null 2>&1; then
  echo "cargo-semver-checks is not installed: cargo install cargo-semver-checks --locked" >&2
  exit 2
fi

metadata=$(cargo metadata --no-deps --format-version 1) || exit 2

# Workspace members that are published (no `publish = false`) and have a
# library or proc-macro target, sorted so that shards are stable.
if (( ${#packages[@]} == 0 )); then
  mapfile -t packages < <(
    python3 -c '
import json, sys
for p in sorted(json.load(sys.stdin)["packages"], key=lambda p: p["name"]):
    if p["publish"] == []:
        continue
    kinds = {k for t in p["targets"] for k in t["kind"]}
    if kinds & {"lib", "rlib", "proc-macro"}:
        print(p["name"])
' <<<"$metadata"
  )
fi

# The crates whose manifest opts out (see the header).
mapfile -t opted_out < <(
  python3 -c '
import json, sys
for p in json.load(sys.stdin)["packages"]:
    if ((p.get("metadata") or {}).get("teksilo") or {}).get("semver-check") is False:
        print(p["name"])
' <<<"$metadata"
)
kept=()
for name in "${packages[@]}"; do
  if [[ " ${opted_out[*]} " == *" $name "* ]]; then
    echo "note: $name is skipped: its manifest sets [package.metadata.teksilo] semver-check = false"
  else
    kept+=("$name")
  fi
done
packages=("${kept[@]}")

if (( ${#packages[@]} == 0 )); then
  echo "no crate to check" >&2
  exit 2
fi

# True if <name> has at least one version on the crates.io sparse index.
on_crates_io() {
  local name="$1" len=${#1} prefix
  if   (( len <= 2 )); then prefix="$len"
  elif (( len == 3 )); then prefix="3/${name:0:1}"
  else prefix="${name:0:2}/${name:2:2}"; fi
  curl -sf -o /dev/null "https://index.crates.io/${prefix}/${name}"
}

notice()  { if [[ -n "${GITHUB_ACTIONS:-}" ]]; then echo "::notice::$*";  else echo "note: $*"; fi; }
warning() { if [[ -n "${GITHUB_ACTIONS:-}" ]]; then echo "::warning::$*"; else echo "warning: $*"; fi; }
failure() { if [[ -n "${GITHUB_ACTIONS:-}" ]]; then echo "::error::$*";   else echo "error: $*"; fi; }

breaking=()
incomplete=()
new=()
checked=0

for i in "${!packages[@]}"; do
  (( i % shard_count == shard_index - 1 )) || continue
  name=${packages[$i]}

  if ! on_crates_io "$name"; then
    new+=("$name")
    echo "== $name: not on crates.io yet, nothing to compare with"
    continue
  fi

  echo "== $name"
  args=(semver-checks -p "$name" --default-features)
  (( release )) || args+=(--release-type minor)
  cargo "${args[@]}"
  status=$?
  checked=$((checked + 1))
  case "$status" in
    0) ;;
    100) breaking+=("$name") ;;
    *) incomplete+=("$name (exit $status)") ;;
  esac
done

echo
echo "checked $checked crate(s); ${#new[@]} new; ${#breaking[@]} with a breaking change; ${#incomplete[@]} not analysed"

if (( ${#incomplete[@]} > 0 )); then
  warning "cargo-semver-checks could not analyse: ${incomplete[*]}"
fi

if (( ${#breaking[@]} > 0 )); then
  if (( release )); then
    failure "breaking change published under a compatible version in: ${breaking[*]}. Release a minor (see CONTRIBUTING.md, Versions and releases)."
    exit 1
  fi
  notice "breaking change since the last release in: ${breaking[*]}. The next release must be a minor."
fi
exit 0
