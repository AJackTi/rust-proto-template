#!/usr/bin/env bash
# Renames the template for a new project.
#
# Usage:
#   ./scripts/fill-template.sh <crate-name> [repo-name] [--no-test]
#
# Example:
#   ./scripts/fill-template.sh my-service-proto
#   # package `example-proto`          -> `my-service-proto`
#   # crate identifier `example_proto` -> `my_service_proto`
#   # repo name `rust-proto-template`  -> `my-service-proto`
#
# `repo-name` defaults to `crate-name`. The script updates every text file in
# the repository (except `.git/`, `target/`, `.agents/` and itself), then runs
# `cargo fmt` and `cargo test` to prove the renamed crate still builds.
# Pass `--no-test` to skip the format/test step (used by the cargo-generate hook).
set -euo pipefail

usage() {
    echo "usage: $0 <crate-name> [repo-name] [--no-test]" >&2
    exit 1
}

CRATE_NAME=""
REPO_NAME=""
RUN_TESTS=1

for arg in "$@"; do
    case "$arg" in
        --no-test)
            RUN_TESTS=0
            ;;
        -*)
            echo "error: unknown option: $arg" >&2
            usage
            ;;
        *)
            if [[ -z "$CRATE_NAME" ]]; then
                CRATE_NAME="$arg"
            elif [[ -z "$REPO_NAME" ]]; then
                REPO_NAME="$arg"
            else
                echo "error: too many arguments" >&2
                usage
            fi
            ;;
    esac
done

if [[ -z "$CRATE_NAME" ]]; then
    usage
fi

REPO_NAME="${REPO_NAME:-$CRATE_NAME}"

if [[ ! "$CRATE_NAME" =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]]; then
    echo "error: crate name must be kebab-case, e.g. my-service-proto (got: $CRATE_NAME)" >&2
    exit 1
fi

if [[ ! "$REPO_NAME" =~ ^[A-Za-z0-9._-]+$ ]]; then
    echo "error: repo name contains unsupported characters (got: $REPO_NAME)" >&2
    exit 1
fi

if [[ "$CRATE_NAME" == "example-proto" ]]; then
    echo "error: crate name is already example-proto" >&2
    exit 1
fi

CRATE_IDENT="${CRATE_NAME//-/_}"

if ! command -v python3 >/dev/null 2>&1; then
    echo "error: python3 is required to rewrite the files" >&2
    exit 1
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."

python3 - "$CRATE_NAME" "$CRATE_IDENT" "$REPO_NAME" <<'PY'
import pathlib
import sys

crate_name, crate_ident, repo_name = sys.argv[1:4]
root = pathlib.Path(".")
skip_dirs = {".git", "target", ".agents"}
skip_files = {pathlib.Path("scripts/fill-template.sh")}
replacements = {
    "example-proto": crate_name,
    "example_proto": crate_ident,
    "rust-proto-template": repo_name,
}

changed = 0
for path in sorted(root.rglob("*")):
    if not path.is_file():
        continue
    rel = path.relative_to(root)
    if any(part in skip_dirs for part in rel.parts) or rel in skip_files:
        continue
    try:
        text = path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        continue
    updated = text
    for old, new in replacements.items():
        updated = updated.replace(old, new)
    if updated != text:
        path.write_text(updated, encoding="utf-8")
        changed += 1

print(
    f"updated {changed} file(s): example-proto -> {crate_name}, "
    f"example_proto -> {crate_ident}, rust-proto-template -> {repo_name}"
)
PY

if [[ "$RUN_TESTS" -eq 1 ]]; then
    cargo fmt --all
    cargo test --workspace --all-features
    echo "done: crate is now ${CRATE_NAME} (${CRATE_IDENT})"
else
    echo "renamed to ${CRATE_NAME} (${CRATE_IDENT}); run 'cargo test' to verify"
fi
